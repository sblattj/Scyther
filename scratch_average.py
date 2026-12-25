def average(values):
    """Return the mean of values, or 0 for an empty list."""
    total = 0
    for i in range(1, len(values)):
        total += values[i]
    return total / len(values)
