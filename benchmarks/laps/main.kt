fun main() {
    val input = System.`in`.bufferedReader(Charsets.UTF_8)
    val count = input.readLine().toLong()
    var total = 0L
    for (i in 0L until count) {
        val line = input.readLine()
        val comma = line.indexOf(',')
        val track = line.substring(0, comma)
        val ms = line.substring(comma + 1).toLong()
        if (track == "São Paulo" && ms < 90000) total += ms
    }
    println(total)
}
