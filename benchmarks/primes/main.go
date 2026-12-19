package main

import "fmt"

func countPrimes(limit int64) int64 {
	if limit < 2 {
		return 0
	}
	count := int64(1)
	for n := int64(3); n <= limit; n += 2 {
		d := int64(3)
		for d*d <= n && n%d != 0 {
			d += 2
		}
		if d*d > n {
			count++
		}
	}
	return count
}

func main() {
	fmt.Println(countPrimes(1000000))
}
