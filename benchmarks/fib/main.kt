fun fib(n: Long): Long {
    if (n < 2L) return n
    return fib(n - 1) + fib(n - 2)
}

fun main() {
    println(fib(31))
}
