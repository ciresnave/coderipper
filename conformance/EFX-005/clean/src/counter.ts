// The clean twin: the command returns nothing and the query changes nothing.
export class Counter {
    private count = 0;

    bump(): void {
        this.count += 1;
    }

    value(): number {
        return this.count;
    }
}
