#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Env, Map, Symbol, Vec};

// ### Contract State Keys ###
// We define keys to access our data in storage.
// TASKS stores the main checklist: Map<u32, (Symbol, bool)>
// COUNTER stores the ID of the next task: u32
const TASKS_KEY: Symbol = symbol_short!("TASKS");
const COUNTER_KEY: Symbol = symbol_short!("COUNTER");

#[contract]
pub struct ChecklistContract;

#[contractimpl]
impl ChecklistContract {
    pub fn add_task(env: Env, description: Symbol) -> u32 {
        let mut counter: u32 = env.storage().instance().get(&COUNTER_KEY).unwrap_or(0);

        counter += 1;

        let mut tasks: Map<u32, (Symbol, bool)> = env
            .storage()
            .instance()
            .get(&TASKS_KEY)
            .unwrap_or_else(|| Map::new(&env));

        tasks.set(counter, (description, false)); // false = not complete

        env.storage().instance().set(&TASKS_KEY, &tasks);
        env.storage().instance().set(&COUNTER_KEY, &counter);

        counter
    }

    pub fn complete_task(env: Env, id: u32) {
        let mut tasks: Map<u32, (Symbol, bool)> = env
            .storage()
            .instance()
            .get(&TASKS_KEY)
            .expect("Tasks map not initialized. Add a task first.");

        let (description, _) = tasks.get(id).expect("Task ID not found");

        tasks.set(id, (description, true));

        env.storage().instance().set(&TASKS_KEY, &tasks);
    }

    pub fn get_task(env: Env, id: u32) -> (Symbol, bool) {
        let tasks: Map<u32, (Symbol, bool)> = env
            .storage()
            .instance()
            .get(&TASKS_KEY)
            .expect("Tasks map not initialized.");

        tasks.get(id).expect("Task ID not found")
    }

    pub fn get_all_tasks(env: Env) -> Map<u32, (Symbol, bool)> {
        env.storage()
            .instance()
            .get(&TASKS_KEY)
            .unwrap_or_else(|| Map::new(&env))
    }
}
