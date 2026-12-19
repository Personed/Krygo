package main

import "fmt"

func simulate(rounds int64) int64 {
	var pace, total int64 = 7, 0
	for i := int64(0); i < rounds; i++ {
		pace = (pace*37 + i) % 1000003
		if pace < 250000 {
			total += 3
		} else if pace < 500000 {
			total += 2
		} else {
			total += 1
		}
	}
	return total
}

func main() {
	fmt.Println(simulate(2000000))
}
