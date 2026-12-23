#![no_std]
//! OrbitEscrow — milestone escrow for freelancers and AI agents on Stellar.
//!
//! Safety properties:
//! - No admin key: nobody can move escrowed funds except through the
//!   payer-release / post-deadline-refund paths below.
//! - Only the payer can release; refund is only possible after the deadline.
//! - Hard amount cap per escrow, deadline must be in the future.
//! - Every state transition emits an event.
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, token, Address, Env,
};

/// Hard cap per escrow: 10,000 tokens at 7 decimals (Stellar SAC convention).
pub const MAX_AMOUNT: i128 = 100_000_000_000;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    NotFound = 1,
    InvalidAmount = 2,
    InvalidDeadline = 3,
    WrongState = 4,
    TooEarly = 5,
    SameParty = 6,
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum State {
    Created = 0,
    Funded = 1,
    Released = 2,
    Refunded = 3,
    Cancelled = 4,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct Escrow {
    pub payer: Address,
    pub payee: Address,
    pub token: Address,
    pub amount: i128,
    pub deadline: u64,
    pub state: State,
}

#[contracttype]
enum DataKey {
    NextId,
    Escrow(u64),
}

#[contract]
pub struct OrbitEscrow;

#[contractimpl]
impl OrbitEscrow {
    /// Create an escrow agreement. Funds move only on `fund`.
    pub fn create(
        env: Env,
        payer: Address,
        payee: Address,
        token: Address,
        amount: i128,
        deadline: u64,
    ) -> Result<u64, Error> {
        payer.require_auth();
        if payer == payee {
            return Err(Error::SameParty);
        }
        if amount <= 0 || amount > MAX_AMOUNT {
            return Err(Error::InvalidAmount);
        }
        if deadline <= env.ledger().timestamp() {
            return Err(Error::InvalidDeadline);
        }
        let id: u64 = env.storage().instance().get(&DataKey::NextId).unwrap_or(0);
        env.storage().instance().set(&DataKey::NextId, &(id + 1));
        let escrow = Escrow {
            payer,
            payee,
            token,
            amount,
            deadline,
            state: State::Created,
        };
        env.storage().persistent().set(&DataKey::Escrow(id), &escrow);
        env.events()
            .publish((symbol_short!("create"), id), amount);
        Ok(id)
    }

    /// Payer deposits the agreed amount into the contract.
    pub fn fund(env: Env, id: u64) -> Result<(), Error> {
        let mut escrow = Self::load(&env, id)?;
        escrow.payer.require_auth();
        if escrow.state != State::Created {
            return Err(Error::WrongState);
        }
        token::Client::new(&env, &escrow.token).transfer(
            &escrow.payer,
            &env.current_contract_address(),
            &escrow.amount,
        );
        escrow.state = State::Funded;
        Self::save(&env, id, &escrow);
        env.events().publish((symbol_short!("fund"), id), escrow.amount);
        Ok(())
    }

    /// Payer approves the milestone: funds go to the payee.
    pub fn release(env: Env, id: u64) -> Result<(), Error> {
        let mut escrow = Self::load(&env, id)?;
        escrow.payer.require_auth();
        if escrow.state != State::Funded {
            return Err(Error::WrongState);
        }
        token::Client::new(&env, &escrow.token).transfer(
            &env.current_contract_address(),
            &escrow.payee,
            &escrow.amount,
        );
        escrow.state = State::Released;
        Self::save(&env, id, &escrow);
        env.events()
            .publish((symbol_short!("release"), id), escrow.amount);
        Ok(())
    }

    /// After the deadline, the payer can reclaim unreleased funds.
    pub fn refund(env: Env, id: u64) -> Result<(), Error> {
        let mut escrow = Self::load(&env, id)?;
        escrow.payer.require_auth();
        if escrow.state != State::Funded {
            return Err(Error::WrongState);
        }
        if env.ledger().timestamp() < escrow.deadline {
            return Err(Error::TooEarly);
        }
        token::Client::new(&env, &escrow.token).transfer(
            &env.current_contract_address(),
            &escrow.payer,
            &escrow.amount,
        );
        escrow.state = State::Refunded;
        Self::save(&env, id, &escrow);
        env.events()
            .publish((symbol_short!("refund"), id), escrow.amount);
        Ok(())
    }

    /// Cancel an unfunded escrow (payer only).
    pub fn cancel(env: Env, id: u64) -> Result<(), Error> {
        let mut escrow = Self::load(&env, id)?;
        escrow.payer.require_auth();
        if escrow.state != State::Created {
            return Err(Error::WrongState);
        }
        escrow.state = State::Cancelled;
        Self::save(&env, id, &escrow);
        env.events().publish((symbol_short!("cancel"), id), escrow.amount);
        Ok(())
    }

    pub fn get(env: Env, id: u64) -> Result<Escrow, Error> {
        Self::load(&env, id)
    }

    fn load(env: &Env, id: u64) -> Result<Escrow, Error> {
        env.storage()
            .persistent()
            .get(&DataKey::Escrow(id))
            .ok_or(Error::NotFound)
    }

    fn save(env: &Env, id: u64, escrow: &Escrow) {
        env.storage().persistent().set(&DataKey::Escrow(id), escrow);
    }
}

mod test;
