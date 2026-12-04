package main

import (
	"fmt"
	"log"
	"os"
	"strings"
)

func main() {
	data, err := os.ReadFile("input.txt")

	if err != nil {
		log.Fatal(err)
	}

	lines := strings.Split(string(data), "\n")
	maxLength := len(lines)
	numSquares := 0

	for rowIdx, line := range lines {
		for colIdx, char := range line {
			if char == '#' {
				// Candidate for top-left of square
				for s := 1; s < min(maxLength-colIdx, maxLength-rowIdx); s++ {
					if lines[rowIdx][colIdx+s] == '#' &&
						lines[rowIdx+s][colIdx] == '#' &&
						lines[rowIdx+s][colIdx+s] == '#' {
						numSquares++
					}
				}
			}
		}
	}
	fmt.Printf("Part one answer: %d\n", numSquares)
}
