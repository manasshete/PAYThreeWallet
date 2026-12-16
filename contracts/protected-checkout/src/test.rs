use super::*;
use soroban_sdk::testutils::{Address as _, Ledger};

const PRICE: i128 = 5_000_000;

struct Fixture {
    env: Env,
    buyer: Address,
    merchant: Address,
    asset: Address,
    checkout: Address,
    id: BytesN<32>,
}

fn setup() -> Fixture {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().with_mut(|ledger| ledger.timestamp = 1_000);
    let admin = Address::generate(&env);
    let buyer = Address::generate(&env);
    let merchant = Address::generate(&env);
    let asset = env.register_stellar_asset_contract_v2(admin).address();
    token::StellarAssetClient::new(&env, &asset).mint(&buyer, &(PRICE * 2));
    let checkout = env.register(ProtectedCheckout, (Offer {
        merchant: merchant.clone(),
        asset: asset.clone(),
        price: PRICE,
        delivery_window_secs: 30,
    },));
    let id = BytesN::from_array(&env, &[42; 32]);
    Fixture { env, buyer, merchant, asset, checkout, id }
}

#[test]
fn holds_funds_and_pays_the_merchant_once_on_buyer_acceptance() {
    let f = setup();
    let client = ProtectedCheckoutClient::new(&f.env, &f.checkout);
    let token = token::Client::new(&f.env, &f.asset);
    assert_eq!(client.checkout(&f.buyer, &f.id).deadline, 1_030);
    assert_eq!(token.balance(&f.checkout), PRICE);
    assert_eq!(token.balance(&f.merchant), 0);
    assert_eq!(client.try_checkout(&f.buyer, &f.id), Err(Ok(Error::OrderExists)));
    assert_eq!(client.accept(&f.buyer, &f.id).status, Status::Paid);
    assert_eq!(token.balance(&f.checkout), 0);
    assert_eq!(token.balance(&f.merchant), PRICE);
    assert_eq!(client.try_refund_expired(&f.buyer, &f.id), Err(Ok(Error::OrderClosed)));
}

#[test]
fn refunds_to_the_buyer_at_the_deadline_without_requiring_a_signer() {
    let f = setup();
    let client = ProtectedCheckoutClient::new(&f.env, &f.checkout);
    client.checkout(&f.buyer, &f.id);
    assert_eq!(client.try_refund_expired(&f.buyer, &f.id), Err(Ok(Error::TooEarly)));
    f.env.ledger().with_mut(|ledger| ledger.timestamp = 1_030);
    assert_eq!(client.try_accept(&f.buyer, &f.id), Err(Ok(Error::DeadlinePassed)));
    f.env.set_auths(&[]);
    assert_eq!(client.refund_expired(&f.buyer, &f.id).status, Status::Refunded);
    let token = token::Client::new(&f.env, &f.asset);
    assert_eq!(token.balance(&f.buyer), PRICE * 2);
    assert_eq!(token.balance(&f.merchant), 0);
    assert_eq!(client.try_refund_expired(&f.buyer, &f.id), Err(Ok(Error::OrderClosed)));
}

#[test]
fn checkout_and_accept_require_buyer_authorization() {
    let f = setup();
    let client = ProtectedCheckoutClient::new(&f.env, &f.checkout);
    f.env.set_auths(&[]);
    assert!(client.try_checkout(&f.buyer, &f.id).is_err());
    assert_eq!(client.get_order(&f.buyer, &f.id), None);
    f.env.mock_all_auths();
    client.checkout(&f.buyer, &f.id);
    f.env.set_auths(&[]);
    assert!(client.try_accept(&f.buyer, &f.id).is_err());
    assert_eq!(client.get_order(&f.buyer, &f.id).unwrap().status, Status::Held);
}
