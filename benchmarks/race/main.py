def simulate(rounds):
    pace, total = 7, 0
    for i in range(rounds):
        pace = (pace * 37 + i) % 1000003
        if pace < 250000:
            total += 3
        elif pace < 500000:
            total += 2
        else:
            total += 1
    return total


print(simulate(2000000))
