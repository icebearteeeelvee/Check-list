# 📋 Soroban Checklist Smart Contract

A simple "To-Do List" or "Checklist" smart contract built on the Soroban platform. This project allows users to add tasks, mark them as complete, and retrieve the full list.

This project is a basic example intended to demonstrate:
* Using Soroban storage (`instance`)
* Storing data in `Map` and scalar (`u32`) types
* Basic contract functions and error handling (`expect`)

## 📜 Contract Functions

* `add_task(description: Symbol) -> u32`
    Adds a new task to the list and returns its unique ID.
* `complete_task(id: u32)`
    Marks a specific task as complete. Panics if the ID is not found.
* `get_task(id: u32) -> (Symbol, bool)`
    Retrieves a single task (description and completion status) by its ID.
* `get_all_tasks() -> Map<u32, (Symbol, bool)>`
    Returns the entire map of tasks, with keys being the task IDs.

## 🛠️ Prerequisites

Before you begin, ensure you have the following tools installed:

* **Rust:** [https://rustup.rs/](https://rustup.rs/)
* **Soroban Wasm Target:** `rustup target add wasm32-unknown-unknown`
* **Stellar CLI:** `cargo install --locked stellar-cli`

## 🏗️ Build

To compile the smart contract into a `.wasm` file, run the following command from the project's root directory:

```bash
stellar contract build
