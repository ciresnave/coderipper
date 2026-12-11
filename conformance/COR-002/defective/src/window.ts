/** @invariant start is never after end */
export class Window {
  constructor(
    readonly start: number,
    readonly end: number,
  ) {}
}
