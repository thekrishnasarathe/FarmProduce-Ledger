#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, log, symbol_short, Address, Env, String, Symbol,
};

// Structure to store produce information
#[contracttype]
#[derive(Clone)]
pub struct Produce {
    pub produce_id: u64,
    pub farm_origin: String,
    pub crop_type: String,
    pub quantity: u64,
    pub quality_grade: String,
    pub harvest_date: u64,
    pub verified: bool,
}

// Mapping produce_id to Produce data
#[contracttype]
pub enum ProduceBook {
    Produce(u64),
}

// Counter for generating unique produce IDs
const PRODUCE_COUNT: Symbol = symbol_short!("P_COUNT");

#[contract]
pub struct FarmProduceLedger;

#[contractimpl]
impl FarmProduceLedger {
    // Function to register new produce on the ledger
    pub fn register_produce(
        env: Env,
        farm_origin: String,
        crop_type: String,
        quantity: u64,
        quality_grade: String,
    ) -> u64 {
        // Get and increment produce counter
        let mut produce_count: u64 = env.storage().instance().get(&PRODUCE_COUNT).unwrap_or(0);
        produce_count += 1;

        // Get current timestamp for harvest date
        let harvest_date = env.ledger().timestamp();

        // Create new produce record
        let produce = Produce {
            produce_id: produce_count,
            farm_origin,
            crop_type,
            quantity,
            quality_grade,
            harvest_date,
            verified: false,
        };

        // Store produce data
        env.storage()
            .instance()
            .set(&ProduceBook::Produce(produce_count), &produce);
        env.storage().instance().set(&PRODUCE_COUNT, &produce_count);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Produce registered with ID: {}", produce_count);
        produce_count
    }

    // Function to verify produce quality and origin
    pub fn verify_produce(env: Env, produce_id: u64) {
        let mut produce = Self::get_produce(env.clone(), produce_id);

        // Ensure produce exists and is not already verified
        if produce.produce_id == 0 {
            log!(&env, "Produce not found!");
            panic!("Produce not found!");
        }

        if produce.verified {
            log!(&env, "Produce already verified!");
            panic!("Produce already verified!");
        }

        // Mark as verified
        produce.verified = true;

        // Update storage
        env.storage()
            .instance()
            .set(&ProduceBook::Produce(produce_id), &produce);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Produce ID: {} has been verified", produce_id);
    }

    // Function to retrieve produce information
    pub fn get_produce(env: Env, produce_id: u64) -> Produce {
        let key = ProduceBook::Produce(produce_id);

        env.storage().instance().get(&key).unwrap_or(Produce {
            produce_id: 0,
            farm_origin: String::from_str(&env, "Not_Found"),
            crop_type: String::from_str(&env, "Not_Found"),
            quantity: 0,
            quality_grade: String::from_str(&env, "Not_Found"),
            harvest_date: 0,
            verified: false,
        })
    }

    // Function to get total registered produce count
    pub fn get_total_produce(env: Env) -> u64 {
        env.storage().instance().get(&PRODUCE_COUNT).unwrap_or(0)
    }
}
