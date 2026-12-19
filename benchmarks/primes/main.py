def count_primes(limit):
    if limit < 2:
        return 0
    count = 1
    for n in range(3, limit + 1, 2):
        d = 3
        while d * d <= n and n % d != 0:
            d += 2
        if d * d > n:
            count += 1
    return count


print(count_primes(1000000))
