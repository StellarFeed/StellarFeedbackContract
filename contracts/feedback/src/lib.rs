#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, token, Address, Bytes, BytesN, Env, Map, Symbol, Vec};

pub const NFT_SYMBOL: Symbol = symbol_short!("FEEDBACK");
pub const NFT_NAME: Symbol = symbol_short!("FeedbackNFT");

#[contract]
pub struct FeedbackContract;

#[derive(Clone)]
pub struct Review {
    pub reviewer: Address,
    pub product_id: Symbol,
    pub rating: u32,
    pub review_hash: BytesN<32>,  // e.g., SHA-256 hash of review text
    pub timestamp: u64,
}

#[contractimpl]
impl FeedbackContract {
    // Storage keys
    fn reviews_key(env: &Env, product_id: Symbol) -> Symbol {
        symbol_short!("reviews").concat(&product_id.to_string())
    }

    fn reputation_key(env: &Env, user: Address) -> Symbol {
        symbol_short!("rep").concat(&user.to_string())
    }

    // Submit a review → increment reputation → mint NFT
    pub fn submit_review(
        env: Env,
        reviewer: Address,
        product_id: Symbol,
        rating: u32,
        review_hash: BytesN<32>,
    ) {
        reviewer.require_auth();

        // Store review
        let mut reviews: Vec<Review> = env.storage().persistent().get(&Self::reviews_key(&env, product_id)).unwrap_or(Vec::new(&env));
        let review = Review {
            reviewer: reviewer.clone(),
            product_id,
            rating,
            review_hash,
            timestamp: env.ledger().timestamp(),
        };
        reviews.push_back(review);
        env.storage().persistent().set(&Self::reviews_key(&env, product_id), &reviews);

        // Increment reputation
        let key = Self::reputation_key(&env, reviewer.clone());
        let mut rep: u32 = env.storage().persistent().get(&key).unwrap_or(0);
        rep += 1;  // Simple +1 per review; can add quality logic later
        env.storage().persistent().set(&key, &rep);

        // Mint NFT (basic – use soroban-token-sdk for full NFT)
        // For real NFT: deploy a token contract or use built-in mint
        // Placeholder: emit event
        env.events().publish(("review_submitted", reviewer, product_id, rating));
    }

    // Get reviews for a product
    pub fn get_reviews(env: Env, product_id: Symbol) -> Vec<Review> {
        env.storage().persistent().get(&Self::reviews_key(&env, product_id)).unwrap_or(Vec::new(&env))
    }

    // Get reputation
    pub fn get_reputation(env: Env, user: Address) -> u32 {
        env.storage().persistent().get(&Self::reputation_key(&env, user)).unwrap_or(0)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::{Address as _, Events};
    use soroban_sdk::{Env, Symbol};

    #[test]
    fn test_submit_and_read() {
        let env = Env::default();
        let contract_id = env.register(FeedbackContract, ());
        let client = FeedbackContractClient::new(&env, &contract_id);

        let user = Address::generate(&env);
        let product = symbol_short!("APPX");

        client.submit_review(&user, &product, &4, &BytesN::from_array(&env, &[0u8; 32]));

        let reviews = client.get_reviews(&product);
        assert_eq!(reviews.len(), 1);

        let rep = client.get_reputation(&user);
        assert_eq!(rep, 1);
    }
}