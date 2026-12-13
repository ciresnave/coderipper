export function labels(ids: number[]): void {
    const prefix = `item `;
    // PERF-HOT: render
    for (const id of ids) {
        emit(prefix, id);
    }
}
