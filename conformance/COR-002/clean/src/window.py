class Window:
    """A time window.

    Invariants:
        start is never after end.
    """

    def __init__(self, start, end):
        if start > end:
            raise ValueError("start is after end")
        self.start = start
        self.end = end


class Transform:
    """A scale-invariant transform."""
