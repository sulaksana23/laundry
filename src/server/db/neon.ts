import "server-only";
import { neon } from "@neondatabase/serverless";
import { Pool, types } from "pg";

// PostgreSQL lokal untuk pengembangan.
//
// Driver Neon (`neon()`) berbicara lewat HTTP ke endpoint Neon, sehingga tidak
// bisa dipakai ke PostgreSQL biasa. Saat LAUNDRY_PG_LOCAL="true", modul ini
// memakai driver `pg` dengan API yang kompatibel: tagged template, `.query()`,
// dan `.transaction()` (termasuk opsi isolationLevel/readOnly). Tanpa flag itu,
// perilaku tetap memakai driver Neon seperti sebelumnya.

type QueryRunner = (text: string, params: unknown[]) => Promise<Record<string, unknown>[]>;
type TransactionOptions = { isolationLevel?: string; readOnly?: boolean };

const ISOLATION_SQL: Record<string, string> = {
  ReadUncommitted: "READ UNCOMMITTED",
  ReadCommitted: "READ COMMITTED",
  RepeatableRead: "REPEATABLE READ",
  Serializable: "SERIALIZABLE",
};

class QueuedQuery implements PromiseLike<Record<string, unknown>[]> {
  readonly runner: QueryRunner;
  readonly text: string;
  readonly params: unknown[];

  constructor(runner: QueryRunner, text: string, params: unknown[]) {
    this.runner = runner;
    this.text = text;
    this.params = params;
  }

  then<TResult1 = Record<string, unknown>[], TResult2 = never>(
    onfulfilled?: ((value: Record<string, unknown>[]) => TResult1 | PromiseLike<TResult1>) | null,
    onrejected?: ((reason: unknown) => TResult2 | PromiseLike<TResult2>) | null,
  ): PromiseLike<TResult1 | TResult2> {
    return this.runner(this.text, this.params).then(onfulfilled, onrejected);
  }

  catch<TResult = never>(onrejected?: ((reason: unknown) => TResult | PromiseLike<TResult>) | null) {
    return this.runner(this.text, this.params).catch(onrejected);
  }

  finally(onfinally?: (() => void) | null) {
    return this.runner(this.text, this.params).finally(onfinally ?? undefined);
  }
}

function interpolate(strings: readonly string[], values: readonly unknown[]): { text: string; params: unknown[] } {
  let text = "";
  const params: unknown[] = [];
  strings.forEach((chunk, index) => {
    text += chunk;
    if (index < values.length) {
      params.push(values[index]);
      text += `$${params.length}`;
    }
  });
  return { text, params };
}

function createLocalSql(connectionString: string) {
  const pool = new Pool({ connectionString, max: 10 });

  // Samakan hasil tipe dengan driver Neon (tanggal & waktu berupa string ISO).
  for (const oid of [1082, 1083, 1114, 1184, 1186]) {
    types.setTypeParser(oid, (value: string) => value);
  }

  const run: QueryRunner = async (text, params) => {
    const result = await pool.query(text, params as unknown[]);
    return result.rows as Record<string, unknown>[];
  };

  const sql = ((strings: TemplateStringsArray, ...values: unknown[]) => {
    const { text, params } = interpolate(strings, values);
    return new QueuedQuery(run, text, params);
  }) as unknown as {
    (strings: TemplateStringsArray, ...values: unknown[]): QueuedQuery;
    query(text: string, params?: unknown[]): QueuedQuery;
    transaction(queries: Array<QueuedQuery | Promise<unknown>>, options?: TransactionOptions): Promise<Record<string, unknown>[][]>;
  };

  sql.query = (text: string, params: unknown[] = []) => new QueuedQuery(run, text, params);

  sql.transaction = async (queries, options) => {
    const client = await pool.connect();
    try {
      const isolation = options?.isolationLevel ? ` ISOLATION LEVEL ${ISOLATION_SQL[options.isolationLevel] ?? ""}` : "";
      const readOnly = options?.readOnly ? " READ ONLY" : "";
      await client.query(`BEGIN${isolation}${readOnly}`);
      const results: Array<Record<string, unknown>[]> = [];
      for (const query of queries) {
        if (query instanceof QueuedQuery) {
          const result = await client.query(query.text, query.params as unknown[]);
          results.push(result.rows as unknown as Record<string, unknown>[]);
        } else {
          results.push((await query) as unknown as Record<string, unknown>[]);
        }
      }
      await client.query("COMMIT");
      return results;
    } catch (error) {
      await client.query("ROLLBACK").catch(() => undefined);
      throw error;
    } finally {
      client.release();
    }
  };

  return sql;
}

let cachedUrl: string | undefined;
let cachedClient: ReturnType<typeof neon> | undefined;

export function getNeonSql() {
  const connectionString = process.env.DATABASE_URL;
  if (!connectionString) throw new Error("DATABASE_URL belum dikonfigurasi.");
  if (!cachedClient || cachedUrl !== connectionString) {
    cachedUrl = connectionString;
    cachedClient =
      process.env.LAUNDRY_PG_LOCAL === "true"
        ? (createLocalSql(connectionString) as unknown as ReturnType<typeof neon>)
        : neon(connectionString);
  }
  return cachedClient;
}
