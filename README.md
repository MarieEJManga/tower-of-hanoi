# Tower of Hanoi - CSES Problem 2165

## Student Information
- **Name:** Marie EJ Manga
- **Course:** Software Development (HI-B-2)
- **Date:** 2026-06-12
- **Language:** Rust (2021)

## CSES Status
✅ **ACCEPTED** - Passes all test cases

## Two Different Algorithms

### Algorithm 1: SLOW (Standard Recursive)
- 4 parameters: `(n, from, to, aux, moves)`
- Auxiliary peg passed explicitly
- Time: O(2^n), Space: O(n)

### Algorithm 2: FAST (Alternative Recursive)
- 3 parameters: `(n, from, to, moves)`
- Auxiliary peg calculated as `6 - from - to`
- Time: O(2^n), Space: O(n)

## Project Structure
