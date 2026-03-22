# Rust High-Low Duel 🦀

A turn-based CLI guessing game where the player and the computer race to find each other's secret numbers. 

## Why I Built This
After taking a break for exams, I wanted to jump back into Rust to refresh my memory on:
* **Standard IO:** Handling user input and string parsing.
* **The `rand` Crate:** Utilizing the latest 2026 API for random number generation.
* **Binary Search:** Implementing a deterministic algorithm for the computer opponent.
* **Control Flow:** Managing a multi-state game loop with `match` and `continue`.

## How it Works
1. You set a secret number for the computer to find.
2. The computer sets a secret number for you to find.
3. You take turns guessing. The computer uses a binary search algorithm to narrow down your number efficiently.
