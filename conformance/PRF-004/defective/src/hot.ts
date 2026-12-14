export function labels(ids: number[]): void {
    // PERF-HOT: render
    for (const id of ids) {
        emit(`item ${id}`);
    }
}
