import type { SVGProps } from 'react';

export type IconName =
    | 'home'
    | 'receipt'
    | 'users'
    | 'tag'
    | 'box'
    | 'flask'
    | 'wallet'
    | 'scale'
    | 'transfer'
    | 'chart'
    | 'history'
    | 'settings'
    | 'search'
    | 'menu'
    | 'close'
    | 'logout'
    | 'plus'
    | 'download'
    | 'upload'
    | 'check'
    | 'alert'
    | 'clock'
    | 'chevronRight';

const paths: Record<IconName, string> = {
    home: 'M3 10.5 12 3l9 7.5M5.25 9.75V20a1 1 0 0 0 1 1h11.5a1 1 0 0 0 1-1V9.75',
    receipt: 'M6 3h12a1 1 0 0 1 1 1v17l-3-2-2 2-2-2-2 2-2-2-3 2V4a1 1 0 0 1 1-1Zm3 5h6M9 12h6M9 16h4',
    users: 'M16 19v-1.5a3.5 3.5 0 0 0-3.5-3.5h-5A3.5 3.5 0 0 0 4 17.5V19M10 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7Zm10 8v-1.5a3.5 3.5 0 0 0-2.6-3.4M15.5 4.6a3.5 3.5 0 0 1 0 6.8',
    tag: 'M20.6 13.4 12 22l-9-9V4h9l8.6 8.6a1 1 0 0 1 0 1.4ZM7.5 8.5h.01',
    box: 'M21 8 12 3 3 8v8l9 5 9-5V8Zm0 0-9 5m0 0L3 8m9 5v8',
    flask: 'M9 3h6M10 3v6.5L4.5 19a1.5 1.5 0 0 0 1.3 2.2h12.4a1.5 1.5 0 0 0 1.3-2.2L14 9.5V3M7.5 15h9',
    wallet: 'M3 7.5A2.5 2.5 0 0 1 5.5 5H18a1 1 0 0 1 1 1v2M3 7.5V18a2 2 0 0 0 2 2h14a1 1 0 0 0 1-1v-3m0 0V9a1 1 0 0 0-1-1H5.5A2.5 2.5 0 0 1 3 7.5m17 8h-4a2 2 0 0 1 0-4h4',
    scale: 'M12 3v18M7 21h10M4 7h16M6.5 7 3 14h7L6.5 7Zm11 0L14 14h7l-3.5-7Z',
    transfer: 'M4 8h14m0 0-3-3m3 3-3 3M20 16H6m0 0 3-3m-3 3 3 3',
    chart: 'M4 20V10m5 10V4m5 16v-7m5 7V8',
    history: 'M3 12a9 9 0 1 0 3-6.7M3 4v5h5m4 0v4l3 2',
    settings:
        'M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6Zm7.4-3a7.4 7.4 0 0 0-.1-1.2l2-1.5-2-3.4-2.3 1a7.5 7.5 0 0 0-2-1.2L14.6 3h-4l-.4 2.7a7.5 7.5 0 0 0-2 1.2l-2.3-1-2 3.4 2 1.5a7.4 7.4 0 0 0 0 2.4l-2 1.5 2 3.4 2.3-1a7.5 7.5 0 0 0 2 1.2l.4 2.7h4l.4-2.7a7.5 7.5 0 0 0 2-1.2l2.3 1 2-3.4-2-1.5c.1-.4.1-.8.1-1.2Z',
    search: 'M11 19a8 8 0 1 0 0-16 8 8 0 0 0 0 16Zm10 2-4.3-4.3',
    menu: 'M4 7h16M4 12h16M4 17h16',
    close: 'M6 6l12 12M18 6 6 18',
    logout: 'M15 4h3a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1h-3M10 8l-4 4 4 4m-4-4h10',
    plus: 'M12 5v14M5 12h14',
    download: 'M12 4v11m0 0-4-4m4 4 4-4M5 20h14',
    upload: 'M12 16V5m0 0-4 4m4-4 4 4M5 20h14',
    check: 'M5 12.5 10 17l9-10',
    alert: 'M12 4 2.5 20h19L12 4Zm0 6v4m0 3h.01',
    clock: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18Zm0-13v5l3 2',
    chevronRight: 'M9 6l6 6-6 6',
};

export function Icon({
    name,
    className,
    ...props
}: { name: IconName; className?: string } & Omit<SVGProps<SVGSVGElement>, 'name'>) {
    return (
        <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth={1.75}
            strokeLinecap="round"
            strokeLinejoin="round"
            className={className ?? 'size-4'}
            aria-hidden="true"
            {...props}
        >
            <path d={paths[name]} />
        </svg>
    );
}
