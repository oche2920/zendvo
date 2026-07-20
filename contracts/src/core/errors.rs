use soroban_sdk::contracterror;

#[contracterror]
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum ContractError {
    Unauthorized = 0,
    InvalidAmount = 1,
    Overflow = 2,
}
