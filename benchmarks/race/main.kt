fun simulate(rounds: Long): Long {
    var pace = 7L
    var total = 0L
    for (i in 0L until rounds) {
        pace = (pace * 37 + i) % 1000003
        total += when {
            pace < 250000 -> 3L
            pace < 500000 -> 2L
            else -> 1L
        }
    }
    return total
}

fun main() {
    println(simulate(2000000))
}
