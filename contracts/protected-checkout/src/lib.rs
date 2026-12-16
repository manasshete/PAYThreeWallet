#![no_std]

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, BytesN, Env,
};

#[contract]
pub struct ProtectedCheckout;

#[contracttype]
#[derive(Clone)]
pub struct Offer {
    pub merchant: Address,
    pub asset: Address,
    pub price: i128,
    pub delivery_window_secs: u32,
}

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Held,
    Paid,
    Refunded,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Order {
    pub deadline: u64,
    pub status: Status,
}

#[contracttype]
enum Key {
    Offer,
    Order(Address, BytesN<32>),
}

#[contractevent]
pub struct OrderChanged {
    #[topic]
    pub buyer: Address,
    #[topic]
    pub id: BytesN<32>,
    pub status: Status,
    pub deadline: u64,
    pub amount: i128,
}

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidOffer = 1,
    OrderExists = 2,
    UnknownOrder = 3,
    OrderClosed = 4,
    DeadlinePassed = 5,
    TooEarly = 6,
}

#[contractimpl]
impl ProtectedCheckout {
    pub fn __constructor(env: Env, offer: Offer) -> Result<(), Error> {
        if offer.price <= 0 || offer.delivery_window_secs == 0
            || offer.merchant == env.current_contract_address()
        {
            return Err(Error::InvalidOffer);
        }
        env.storage().instance().set(&Key::Offer, &offer);
        extend_instance(&env);
        Ok(())
    }

    pub fn offer(env: Env) -> Offer {
        env.storage().instance().get(&Key::Offer).unwrap()
    }

    pub fn get_order(env: Env, buyer: Address, id: BytesN<32>) -> Option<Order> {
        env.storage().persistent().get(&Key::Order(buyer, id))
    }

    pub fn checkout(env: Env, buyer: Address, id: BytesN<32>) -> Result<Order, Error> {
        buyer.require_auth();
        let offer = Self::offer(env.clone());
        let key = Key::Order(buyer.clone(), id.clone());
        if env.storage().persistent().has(&key) {
            return Err(Error::OrderExists);
        }
        let deadline = env.ledger().timestamp()
            .checked_add(u64::from(offer.delivery_window_secs))
            .ok_or(Error::InvalidOffer)?;
        let order = Order { deadline, status: Status::Held };
        save_order(&env, &key, &order, buyer.clone(), id, offer.price);
        token::Client::new(&env, &offer.asset)
            .transfer(&buyer, &env.current_contract_address(), &offer.price);
        Ok(order)
    }

    /// Explicit buyer-approved release for the escrow milestone.
    pub fn accept(env: Env, buyer: Address, id: BytesN<32>) -> Result<Order, Error> {
        buyer.require_auth();
        let key = Key::Order(buyer.clone(), id.clone());
        let mut order = held_order(&env, &key)?;
        if env.ledger().timestamp() >= order.deadline {
            return Err(Error::DeadlinePassed);
        }
        let offer = Self::offer(env.clone());
        order.status = Status::Paid;
        save_order(&env, &key, &order, buyer, id, offer.price);
        token::Client::new(&env, &offer.asset)
            .transfer(&env.current_contract_address(), &offer.merchant, &offer.price);
        Ok(order)
    }

    /// Anyone can invoke a timeout. Funds always return to the recorded buyer.
    pub fn refund_expired(env: Env, buyer: Address, id: BytesN<32>) -> Result<Order, Error> {
        let key = Key::Order(buyer.clone(), id.clone());
        let mut order = held_order(&env, &key)?;
        if env.ledger().timestamp() < order.deadline {
            return Err(Error::TooEarly);
        }
        let offer = Self::offer(env.clone());
        order.status = Status::Refunded;
        save_order(&env, &key, &order, buyer.clone(), id, offer.price);
        token::Client::new(&env, &offer.asset)
            .transfer(&env.current_contract_address(), &buyer, &offer.price);
        Ok(order)
    }
}

fn held_order(env: &Env, key: &Key) -> Result<Order, Error> {
    let order: Order = env.storage().persistent().get(key).ok_or(Error::UnknownOrder)?;
    if order.status != Status::Held {
        return Err(Error::OrderClosed);
    }
    Ok(order)
}

fn save_order(env: &Env, key: &Key, order: &Order, buyer: Address, id: BytesN<32>, amount: i128) {
    let ttl = env.storage().max_ttl().min(120_960);
    env.storage().persistent().set(key, order);
    env.storage().persistent().extend_ttl(key, ttl / 2, ttl);
    extend_instance(env);
    OrderChanged { buyer, id, status: order.status, deadline: order.deadline, amount }.publish(env);
}

fn extend_instance(env: &Env) {
    let ttl = env.storage().max_ttl().min(120_960);
    env.storage().instance().extend_ttl(ttl / 2, ttl);
}

#[cfg(test)]
mod test;
