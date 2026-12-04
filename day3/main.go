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
	numSquaresPartOne := 0
	numSquaresPartTwo := 0

	for rowIdx, line := range lines {
		for colIdx, char := range line {
			if char == '#' {
				// Candidate for top-left-most corner of square
				for s := 1; s < min(maxLength-colIdx, maxLength-rowIdx); s++ {
					if lines[rowIdx][colIdx+s] == '#' &&
						lines[rowIdx+s][colIdx] == '#' &&
						lines[rowIdx+s][colIdx+s] == '#' {
						numSquaresPartOne++
					}

				}
				// Go through all partitions of s of length 2 (excluding s + 0)
				for s := 1; s < maxLength-rowIdx; s++ {
					jStart := min(s, maxLength-colIdx-1)
					iStart := s - jStart
					for i, j := iStart, jStart; i <= s && j > 0 && colIdx >= i; i, j = i+1, j-1 {
						if lines[rowIdx+i][colIdx+j] == '#' &&
							lines[rowIdx+j][colIdx-i] == '#' &&
							lines[rowIdx+i+j][colIdx+j-i] == '#' {
							numSquaresPartTwo++
						}
					}
				}
			}
		}
	}
	fmt.Printf("Part one answer: %d\n", numSquaresPartOne)
	fmt.Printf("Part two answer: %d\n", numSquaresPartTwo)
}
