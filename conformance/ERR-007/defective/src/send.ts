// The seeded defect: the send can reject (line 3) and skip the close on line 4.
export async function sendOne(open: () => Promise<Conn>): Promise<void> {
    const conn = await open(); await conn.send(1);
    await conn.close();
}

interface Conn {
    send(value: number): Promise<void>;
    close(): Promise<void>;
}
