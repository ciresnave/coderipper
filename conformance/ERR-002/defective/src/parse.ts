// The seeded defect: an ordinary function takes every error and hides it (line 5).
export function parse(text: string): unknown {
    try {
        return JSON.parse(text);
    } catch {
        return null;
    }
}
