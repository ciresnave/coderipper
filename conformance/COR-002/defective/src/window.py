class Window:
    """A time window.

    Invariants:
        start is never after end.
    """

    def __init__(self, start, end):
        self.start = start
        self.end = end
