/** @invariant start is never after end */
export class Window {
  constructor(
    readonly start: number,
    readonly end: number,
  ) {
    if (start > end) {
      throw new Error("start is after end");
    }
  }
}

/** A scale-invariant transform. */
export class Transform {}
