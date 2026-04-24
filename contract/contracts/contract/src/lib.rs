#![no_std]
use soroban_sdk::{contract, contractimpl, Env, Symbol, symbol_short, Map, Address};

#[contract]
pub struct IdeaContract;

#[contractimpl]
impl IdeaContract {
    // Store data for a user
    pub fn set_data(env: Env, user: Address, value: Symbol) {
        let key = (symbol_short!("DATA"), user.clone());
        env.storage().instance().set(&key, &value);
    }

    // Retrieve stored data
    pub fn get_data(env: Env, user: Address) -> Symbol {
        let key = (symbol_short!("DATA"), user);
        env.storage().instance().get(&key).unwrap()
    }

    // Example: increment a counter
    pub fn increment(env: Env) -> u32 {
        let key = symbol_short!("COUNT");
        let mut count: u32 = env.storage().instance().get(&key).unwrap_or(0);
        count += 1;
        env.storage().instance().set(&key, &count);
        count
    }
}