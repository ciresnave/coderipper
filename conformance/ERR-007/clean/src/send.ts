// The clean twin: the close is in a finally block, so a rejected send cannot skip it.
export async function sendOne(open: () => Promise<Conn>): Promise<void> {
    const conn = await open();
    try {
        await conn.send(1);
    } finally {
        await conn.close();
    }
}

interface Conn {
    send(value: number): Promise<void>;
    close(): Promise<void>;
}
