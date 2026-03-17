#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, BytesN, Env, Symbol, Vec};

pub const NFT_SYMBOL: Symbol = symbol_short!("FEEDBACK");
pub const NFT_NAME: Symbol = symbol_short!("FDBK_NFT");

#[contract]
pub struct FeedbackContract;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Review {
    pub reviewer: Address,
    pub product_id: Symbol,
    pub rating: u32,
    pub review_hash: BytesN<32>,  // e.g., SHA-256 hash of review text
    pub timestamp: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
enum DataKey {
    Reviews(Symbol),
    Reputation(Address),
}

#[contractimpl]
impl FeedbackContract {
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
        let reviews_key = DataKey::Reviews(product_id.clone());
        let mut reviews: Vec<Review> = env
            .storage()
            .persistent()
            .get(&reviews_key)
            .unwrap_or(Vec::new(&env));
        let review = Review {
            reviewer: reviewer.clone(),
            product_id: product_id.clone(),
            rating,
            review_hash,
            timestamp: env.ledger().timestamp(),
        };
        reviews.push_back(review);
        env.storage().persistent().set(&reviews_key, &reviews);

        // Increment reputation
        let rep_key = DataKey::Reputation(reviewer.clone());
        let mut rep: u32 = env.storage().persistent().get(&rep_key).unwrap_or(0);
        rep += 1;  // Simple +1 per review; can add quality logic later
        env.storage().persistent().set(&rep_key, &rep);

        // Mint NFT (basic – use soroban-token-sdk for full NFT)
        // For real NFT: deploy a token contract or use built-in mint
        // Placeholder: emit event
        env.events()
            .publish((symbol_short!("rev_sub"), reviewer, product_id), rating);
    }

    // Get reviews for a product
    pub fn get_reviews(env: Env, product_id: Symbol) -> Vec<Review> {
        env.storage()
            .persistent()
            .get(&DataKey::Reviews(product_id))
            .unwrap_or(Vec::new(&env))
    }

    // Get reputation
    pub fn get_reputation(env: Env, user: Address) -> u32 {
        env.storage()
            .persistent()
            .get(&DataKey::Reputation(user))
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::Env;

    #[test]
    fn test_submit_and_read() {
        let env = Env::default();
        env.mock_all_auths();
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