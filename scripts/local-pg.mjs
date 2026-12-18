// Klien SQL kompatibel Neon di atas node-postgres untuk PostgreSQL lokal.
// Dipakai scripts/migrate.mjs dan scripts/seed-demo.mjs saat LAUNDRY_PG_LOCAL=true.
// API yang didukung: tagged template, .query(text, params), .transaction([...]).
import pg from "pg";

const ISOLATION_SQL = {
  ReadUncommitted: "READ UNCOMMITTED",
  ReadCommitted: "READ COMMITTED",
  RepeatableRead: "REPEATABLE READ",
  Serializable: "SERIALIZABLE",
};

function interpolate(strings, values) {
  let text = "";
  const params = [];
  strings.forEach((chunk, index) => {
    text += chunk;
    if (index < values.length) {
      params.push(values[index]);
      text += `$${params.length}`;
    }
  });
  return { text, params };
}

export function createLocalSql(connectionString) {
  const pool = new pg.Pool({ connectionString, max: 5 });
  // Samakan hasil tipe dengan driver Neon: tanggal/waktu berupa string.
  for (const oid of [1082, 1083, 1114, 1184, 1186]) {
    pg.types.setTypeParser(oid, (value) => value);
  }

  class QueuedQuery {
    constructor(text, params) {
      this.text = text;
      this.params = params;
    }
    then(onfulfilled, onrejected) {
      return pool.query(this.text, this.params).then((result) => result.rows).then(onfulfilled, onrejected);
    }
    catch(onrejected) {
      return pool.query(this.text, this.params).then((result) => result.rows).catch(onrejected);
    }
    finally(onfinally) {
      return pool.query(this.text, this.params).then((result) => result.rows).finally(onfinally);
    }
  }

  const sql = (strings, ...values) => {
    const { text, params } = interpolate(strings, values);
    return new QueuedQuery(text, params);
  };

  sql.query = (text, params = []) => new QueuedQuery(text, params);

  sql.transaction = async (queries, options = {}) => {
    const client = await pool.connect();
    try {
      const isolation = options.isolationLevel ? ` ISOLATION LEVEL ${ISOLATION_SQL[options.isolationLevel] ?? ""}` : "";
      const readOnly = options.readOnly ? " READ ONLY" : "";
      await client.query(`BEGIN${isolation}${readOnly}`);
      const results = [];
      for (const query of queries) {
        if (query instanceof QueuedQuery) {
          const result = await client.query(query.text, query.params);
          results.push(result.rows);
        } else {
          results.push(await query);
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

  sql.end = () => pool.end();
  return sql;
}
