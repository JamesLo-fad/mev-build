// Smart Contract Bytecode
// Sandooo.sol contract bytecode for deployment

use ethers::types::Bytes;

/// Sandooo contract bytecode (compiled from contracts/src/Sandooo.sol)
/// This is the deployment bytecode that will be used if contract needs to be deployed
pub const SANDOOO_BYTECODE: &str = "PLACEHOLDER_BYTECODE";

/// Get Sandooo contract bytecode as Bytes
pub fn sandooo_bytecode() -> Bytes {
    // In production, this would be the actual compiled bytecode
    // For now, return empty bytes as contract should be pre-deployed
    Bytes::from(vec![])
}

/// Sandooo contract ABI
/// Used for encoding function calls
pub const SANDOOO_ABI: &str = r#"[
    {
        "inputs": [],
        "stateMutability": "nonpayable",
        "type": "constructor"
    },
    {
        "inputs": [],
        "name": "getOwner",
        "outputs": [
            {
                "internalType": "address",
                "name": "",
                "type": "address"
            }
        ],
        "stateMutability": "view",
        "type": "function"
    },
    {
        "inputs": [
            {
                "internalType": "address",
                "name": "token",
                "type": "address"
            },
            {
                "internalType": "uint256",
                "name": "amount",
                "type": "uint256"
            }
        ],
        "name": "recoverToken",
        "outputs": [],
        "stateMutability": "nonpayable",
        "type": "function"
    },
    {
        "stateMutability": "payable",
        "type": "receive"
    },
    {
        "stateMutability": "payable",
        "type": "fallback"
    }
]"#;

/// Get Sandooo contract ABI
pub fn sandooo_abi() -> &'static str {
    SANDOOO_ABI
}
