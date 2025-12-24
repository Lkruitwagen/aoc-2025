package main

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"strconv"
	"math"
)

func maybe_panic(e error) {
	if e != nil {
		panic(e)
	}
}

func main() {
    // load the path to the input file
	path := filepath.Join( "..", "input.txt")

	// read the file
	data, err := os.ReadFile(path)
	maybe_panic(err)

	// split string data by newlines
	//lines := string(data)

	lines := strings.Split(string(data), "\n")
	fmt.Println(lines[0])
	fmt.Println(len(lines))

	current_dial := 50

	dial_history := make([]int, len(lines)+1)
	dial_history[0] = current_dial

	for i, line := range lines {
		if string(line[0]) == "R" {
			j, err := strconv.Atoi(string(line[1:]))
			maybe_panic(err)
			current_dial += j
		} else if string(line[0]) == "L" {
			j, err := strconv.Atoi(string(line[1:]))
			maybe_panic(err)
			current_dial -= j
		} else {
			panic("unknown direction")
		}
		dial_history[i+1] = current_dial
		}


	// print the data
	fmt.Println(dial_history)

	var pwd int = 0
	for _, deg := range dial_history {
		rad := float64(deg) * (math.Pi / 100.0)
		sin := math.Sin(rad)
		fmt.Println("deg:", deg, " sin:", sin)
		if math.Abs(sin) < 1e-9 {
			pwd += 1
		}
	}

	fmt.Println("Total pwd:", pwd)

}