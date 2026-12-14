// The seeded defect: `bump` changes the count and returns it (reported at the method name, line 5).
export class Counter {
    private count = 0;

    bump(): number {
        this.count += 1;
        return this.count;
    }
}
