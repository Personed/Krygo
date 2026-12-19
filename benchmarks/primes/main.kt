fun countPrimes(limit: Long): Long {
    if (limit < 2) return 0
    var count = 1L
    var n = 3L
    while (n <= limit) {
        var d = 3L
        while (d * d <= n && n % d != 0L) d += 2
        if (d * d > n) count++
        n += 2
    }
    return count
}

fun main() {
    println(countPrimes(1000000))
}
