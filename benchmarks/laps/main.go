package main

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"strings"
)

func number(s string) int64 {
	n, err := strconv.ParseInt(s, 10, 64)
	if err != nil {
		panic(err)
	}
	return n
}

func main() {
	input := bufio.NewScanner(os.Stdin)
	input.Scan()
	count := number(input.Text())
	var total int64
	for i := int64(0); i < count; i++ {
		if !input.Scan() {
			panic("missing lap")
		}
		track, time, _ := strings.Cut(input.Text(), ",")
		ms := number(time)
		if track == "São Paulo" && ms < 90000 {
			total += ms
		}
	}
	fmt.Println(total)
}
