// SPDX-License-Identifier: MIT
pragma solidity 0.8.20;

/**
 * @title Sandooo - Gas-Optimized Sandwich Bot Contract
 * @notice Ultra-optimized contract for executing sandwich attacks on Uniswap V2
 * @dev Written in Yul for maximum gas efficiency
 *
 * Security Features:
 * - Owner-only execution
 * - Block number validation (prevents uncle block attacks)
 * - No token approvals needed
 * - Emergency recovery functions
 *
 * Gas Optimizations:
 * - Yul assembly for low-level control
 * - Custom calldata encoding (no ABI overhead)
 * - Inline token transfers
 * - Minimal storage usage
 */
contract Sandooo {

    // ============ Storage ============

    /// @notice Contract owner (set at deployment)
    address private immutable owner;

    // ============ Constants ============

    /// @dev ERC20 transfer function selector: transfer(address,uint256)
    bytes4 private constant TOKEN_TRANSFER_ID = 0xa9059cbb;

    /// @dev Uniswap V2 swap function selector: swap(uint256,uint256,address,bytes)
    bytes4 private constant V2_SWAP_ID = 0x022c0d9f;

    // ============ Constructor ============

    constructor() {
        owner = msg.sender;
    }

    /// @notice Allow contract to receive ETH
    receive() external payable {}

    // ============ Main Functions ============

    /**
     * @notice Recover ERC20 tokens or ETH from contract
     * @param token Token address (address(0) for ETH)
     * @param amount Amount to recover
     */
    function recoverToken(address token, uint256 amount) external {
        require(msg.sender == owner, "NOT_OWNER");

        if (token == address(0)) {
            // Recover ETH
            (bool success,) = msg.sender.call{value: amount}("");
            require(success, "ETH_TRANSFER_FAILED");
        } else {
            // Recover ERC20
            (bool success,) = token.call(
                abi.encodeWithSelector(TOKEN_TRANSFER_ID, msg.sender, amount)
            );
            require(success, "TOKEN_TRANSFER_FAILED");
        }
    }

    /**
     * @notice Get contract owner
     * @return Owner address
     */
    function getOwner() external view returns (address) {
        return owner;
    }

    // ============ Fallback Function ============

    /**
     * @notice Fallback function for executing sandwich swaps
     * @dev Uses custom calldata format for gas efficiency
     *
     * Calldata Structure (abi.encodePacked):
     * ┌──────────────┬────────┬─────────────────────────────────┐
     * │ Field        │ Bytes  │ Description                     │
     * ├──────────────┼────────┼─────────────────────────────────┤
     * │ blockNumber  │ 0-7    │ Target block (uint64)           │
     * │ [swaps]      │ 8+     │ Array of swap instructions      │
     * └──────────────┴────────┴─────────────────────────────────┘
     *
     * Each Swap Instruction (105 bytes):
     * ┌──────────────┬────────┬─────────────────────────────────┐
     * │ Field        │ Bytes  │ Description                     │
     * ├──────────────┼────────┼─────────────────────────────────┤
     * │ zeroForOne   │ 0      │ Direction: 0 or 1 (uint8)       │
     * │ pair         │ 1-20   │ Uniswap V2 pair address         │
     * │ tokenIn      │ 21-40  │ Input token address             │
     * │ amountIn     │ 41-72  │ Input amount (uint256)          │
     * │ amountOut    │ 73-104 │ Expected output (uint256)       │
     * └──────────────┴────────┴─────────────────────────────────┘
     *
     * Example Usage:
     * Frontrun: WETH -> TOKEN (buy)
     * Victim:   WETH -> TOKEN (buy, price increases)
     * Backrun:  TOKEN -> WETH (sell at higher price)
     */
    fallback() external payable {
        // Only owner can execute
        require(msg.sender == owner, "NOT_OWNER");

        assembly {
            // ============ Block Number Validation ============

            // Extract block number from first 8 bytes (uint64)
            // Shift right by 192 bits (24 bytes) to get the uint64 value
            let targetBlockNumber := shr(192, calldataload(0))

            // Revert if not executing in target block
            // This prevents uncle block attacks
            if iszero(eq(targetBlockNumber, number())) {
                revert(0, 0)
            }

            // ============ Process Swap Instructions ============

            // Get memory pointer for scratch space
            let ptr := mload(0x40)
            let calldataEnd := calldatasize()

            // Start reading after block number (offset 8)
            for { let offset := 8 } lt(offset, calldataEnd) { } {

                // ---- Extract Swap Parameters ----

                // Read zeroForOne flag (1 byte)
                // Shift right by 248 bits to get uint8
                let zeroForOne := shr(248, calldataload(offset))

                // Read pair address (20 bytes, starting at offset+1)
                // Shift right by 96 bits to get address
                let pair := shr(96, calldataload(add(offset, 1)))

                // Read tokenIn address (20 bytes, starting at offset+21)
                let tokenIn := shr(96, calldataload(add(offset, 21)))

                // Read amountIn (32 bytes, starting at offset+41)
                let amountIn := calldataload(add(offset, 41))

                // Read amountOut (32 bytes, starting at offset+73)
                let amountOut := calldataload(add(offset, 73))

                // Move offset forward by 105 bytes for next swap
                offset := add(offset, 105)

                // ---- Execute Token Transfer ----

                // Prepare transfer(pair, amountIn) call
                // Store function selector at memory position
                mstore(ptr, TOKEN_TRANSFER_ID)
                // Store pair address parameter
                mstore(add(ptr, 4), pair)
                // Store amount parameter
                mstore(add(ptr, 36), amountIn)

                // Call tokenIn.transfer(pair, amountIn)
                // Using 68 bytes of calldata (4 bytes selector + 64 bytes params)
                let transferSuccess := call(
                    gas(),      // Forward all gas
                    tokenIn,    // Call token contract
                    0,          // No ETH value
                    ptr,        // Calldata start
                    68,         // Calldata size
                    0,          // No return data needed
                    0           // No return data size
                )

                // Revert if transfer failed
                if iszero(transferSuccess) {
                    revert(0, 0)
                }

                // ---- Execute Uniswap V2 Swap ----

                // Prepare swap call based on direction
                // swap(amount0Out, amount1Out, to, data)

                // Store swap function selector
                mstore(ptr, V2_SWAP_ID)

                // Determine which amount goes where based on zeroForOne
                switch zeroForOne
                case 0 {
                    // Token0 -> Token1: amount0Out = 0, amount1Out = amountOut
                    mstore(add(ptr, 4), 0)
                    mstore(add(ptr, 36), amountOut)
                }
                case 1 {
                    // Token1 -> Token0: amount0Out = amountOut, amount1Out = 0
                    mstore(add(ptr, 4), amountOut)
                    mstore(add(ptr, 36), 0)
                }

                // Store recipient (this contract)
                mstore(add(ptr, 68), address())

                // Store empty bytes offset (0x80 = 128 for empty bytes)
                mstore(add(ptr, 100), 0x80)

                // Call pair.swap(amount0Out, amount1Out, address(this), "")
                // Using 164 bytes of calldata
                let swapSuccess := call(
                    gas(),      // Forward all gas
                    pair,       // Call pair contract
                    0,          // No ETH value
                    ptr,        // Calldata start
                    164,        // Calldata size (4 + 32*4 + 36)
                    0,          // No return data needed
                    0           // No return data size
                )

                // Revert if swap failed
                if iszero(swapSuccess) {
                    revert(0, 0)
                }
            }
        }
    }
}
