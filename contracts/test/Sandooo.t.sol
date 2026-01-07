// SPDX-License-Identifier: MIT
pragma solidity 0.8.20;

import "forge-std/Test.sol";
import "forge-std/console.sol";
import "../src/Sandooo.sol";

// Interfaces for testing
interface IWETH {
    function deposit() external payable;
    function transfer(address to, uint256 value) external returns (bool);
    function balanceOf(address owner) external view returns (uint256);
}

interface IERC20 {
    function balanceOf(address owner) external view returns (uint256);
    function transfer(address to, uint256 value) external returns (bool);
}

interface IUniswapV2Pair {
    function getReserves() external view returns (uint112 reserve0, uint112 reserve1, uint32 blockTimestampLast);
    function token0() external view returns (address);
    function token1() external view returns (address);
    function swap(uint amount0Out, uint amount1Out, address to, bytes calldata data) external;
}

/**
 * @title Sandooo Contract Tests
 * @notice Comprehensive test suite for the Sandooo sandwich bot contract
 */
contract SandoooTest is Test {
    Sandooo public bot;

    // Mainnet addresses
    IWETH public constant weth = IWETH(0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2);
    address public constant usdt = 0xdAC17F958D2ee523a2206206994597C13D831ec7;
    address public constant wethUsdtPair = 0x0d4a11d5EEaaC28EC3F61d100daF4d40471f1852;

    // Test parameters
    uint256 public constant INITIAL_WETH_AMOUNT = 100000000000000000; // 0.1 ETH

    // Allow contract to receive ETH
    receive() external payable {}

    function setUp() public {
        console.log("Setting up Sandooo test environment...");

        // Deploy the sandwich contract
        bot = new Sandooo();
        console.log("Bot deployed at:", address(bot));
        console.log("Bot owner:", bot.getOwner());

        vm.label(address(bot), "SandoooBot");
        vm.label(address(weth), "WETH");
        vm.label(usdt, "USDT");
        vm.label(wethUsdtPair, "WETH-USDT-Pair");
    }

    /**
     * @notice Test 1: Verify contract deployment and owner
     */
    function test_Deployment() public {
        assertEq(bot.getOwner(), address(this), "Owner should be test contract");
        console.log("✓ Deployment test passed");
    }

    /**
     * @notice Test 2: Test token recovery (ERC20)
     */
    function test_RecoverERC20() public {
        console.log("\n=== Testing ERC20 Recovery ===");

        // Wrap ETH to WETH
        weth.deposit{value: INITIAL_WETH_AMOUNT}();
        uint256 initialBalance = weth.balanceOf(address(this));
        console.log("Initial WETH balance:", initialBalance);

        // Transfer WETH to bot
        weth.transfer(address(bot), INITIAL_WETH_AMOUNT);
        uint256 botBalance = weth.balanceOf(address(bot));
        console.log("Bot WETH balance:", botBalance);

        assertEq(botBalance, INITIAL_WETH_AMOUNT, "Bot should have WETH");

        // Recover WETH
        bot.recoverToken(address(weth), botBalance);
        uint256 botBalanceAfter = weth.balanceOf(address(bot));
        console.log("Bot WETH balance after recover:", botBalanceAfter);

        assertEq(botBalanceAfter, 0, "Bot should have 0 WETH after recovery");
        console.log("✓ ERC20 recovery test passed");
    }

    /**
     * @notice Test 3: Test ETH recovery
     */
    function test_RecoverETH() public {
        console.log("\n=== Testing ETH Recovery ===");

        uint256 initialEthBalance = address(this).balance;
        console.log("Initial ETH balance:", initialEthBalance);

        // Send ETH to bot
        (bool sent,) = address(bot).call{value: INITIAL_WETH_AMOUNT}("");
        require(sent, "Failed to send ETH to bot");

        uint256 botEthBalance = address(bot).balance;
        console.log("Bot ETH balance:", botEthBalance);

        assertEq(botEthBalance, INITIAL_WETH_AMOUNT, "Bot should have ETH");

        // Recover ETH (use address(0) for ETH)
        bot.recoverToken(address(0), botEthBalance);

        uint256 botEthBalanceAfter = address(bot).balance;
        console.log("Bot ETH balance after recover:", botEthBalanceAfter);

        assertEq(botEthBalanceAfter, 0, "Bot should have 0 ETH after recovery");
        console.log("✓ ETH recovery test passed");
    }

    /**
     * @notice Test 4: Test actual swap on Uniswap V2
     */
    function test_UniswapV2Swap() public {
        console.log("\n=== Testing Uniswap V2 Swap ===");

        // Wrap ETH and send to bot
        weth.deposit{value: INITIAL_WETH_AMOUNT}();
        weth.transfer(address(bot), INITIAL_WETH_AMOUNT);

        uint256 startingWethBalance = weth.balanceOf(address(bot));
        console.log("Starting WETH balance:", startingWethBalance);

        // Get pair info
        IUniswapV2Pair pair = IUniswapV2Pair(wethUsdtPair);
        address token0 = pair.token0();
        address token1 = pair.token1();

        console.log("Token0:", token0);
        console.log("Token1:", token1);

        // Determine if WETH is token0 or token1
        uint8 zeroForOne = address(weth) == token0 ? 1 : 0;
        console.log("ZeroForOne:", zeroForOne);

        // Get reserves
        (uint112 reserve0, uint112 reserve1,) = pair.getReserves();
        console.log("Reserve0:", reserve0);
        console.log("Reserve1:", reserve1);

        // Calculate expected output using Uniswap formula
        // amountOut = (amountIn * 997 * reserveOut) / (reserveIn * 1000 + amountIn * 997)
        uint256 reserveIn = zeroForOne == 1 ? reserve0 : reserve1;
        uint256 reserveOut = zeroForOne == 1 ? reserve1 : reserve0;

        uint256 amountInWithFee = INITIAL_WETH_AMOUNT * 997;
        uint256 numerator = amountInWithFee * reserveOut;
        uint256 denominator = reserveIn * 1000 + amountInWithFee;
        uint256 expectedAmountOut = numerator / denominator;

        console.log("Amount in:", INITIAL_WETH_AMOUNT);
        console.log("Expected amount out:", expectedAmountOut);

        // Build calldata
        bytes memory swapCalldata = abi.encodePacked(
            uint64(block.number),        // Block number
            uint8(zeroForOne),           // Direction
            address(pair),               // Pair address
            address(weth),               // TokenIn
            uint256(INITIAL_WETH_AMOUNT), // AmountIn
            uint256(expectedAmountOut)   // AmountOut
        );

        console.log("Calldata length:", swapCalldata.length);
        console.logBytes(swapCalldata);

        // Execute swap
        (bool success,) = address(bot).call(swapCalldata);
        require(success, "Swap failed");

        // Check USDT balance
        uint256 usdtBalance = IERC20(usdt).balanceOf(address(bot));
        console.log("Bot USDT balance after swap:", usdtBalance);

        assertGt(usdtBalance, 0, "Bot should have received USDT");
        assertGe(usdtBalance, expectedAmountOut, "Should receive at least expected amount");

        console.log("✓ Uniswap V2 swap test passed");
    }

    /**
     * @notice Test 5: Test multiple swaps in one transaction
     */
    function test_MultipleSwaps() public {
        console.log("\n=== Testing Multiple Swaps ===");

        // Send enough WETH for two swaps
        uint256 totalAmount = INITIAL_WETH_AMOUNT * 2;
        weth.deposit{value: totalAmount}();
        weth.transfer(address(bot), totalAmount);

        // First swap: WETH -> USDT
        IUniswapV2Pair pair = IUniswapV2Pair(wethUsdtPair);
        address token0 = pair.token0();
        uint8 zeroForOne = address(weth) == token0 ? 1 : 0;

        (uint112 reserve0, uint112 reserve1,) = pair.getReserves();
        uint256 reserveIn = zeroForOne == 1 ? reserve0 : reserve1;
        uint256 reserveOut = zeroForOne == 1 ? reserve1 : reserve0;

        uint256 expectedAmountOut1 = (INITIAL_WETH_AMOUNT * 997 * reserveOut) / (reserveIn * 1000 + INITIAL_WETH_AMOUNT * 997);

        // Build calldata for two swaps
        bytes memory swapCalldata = abi.encodePacked(
            uint64(block.number),
            // First swap
            uint8(zeroForOne),
            address(pair),
            address(weth),
            uint256(INITIAL_WETH_AMOUNT),
            uint256(expectedAmountOut1),
            // Second swap (same parameters)
            uint8(zeroForOne),
            address(pair),
            address(weth),
            uint256(INITIAL_WETH_AMOUNT),
            uint256(expectedAmountOut1)
        );

        console.log("Multi-swap calldata length:", swapCalldata.length);

        // Execute swaps
        (bool success,) = address(bot).call(swapCalldata);
        require(success, "Multiple swaps failed");

        uint256 usdtBalance = IERC20(usdt).balanceOf(address(bot));
        console.log("Bot USDT balance after double swap:", usdtBalance);

        assertGt(usdtBalance, expectedAmountOut1, "Should have more than single swap");
        console.log("✓ Multiple swaps test passed");
    }

    /**
     * @notice Test 6: Test block number validation (should revert)
     */
    function testFail_WrongBlockNumber() public {
        console.log("\n=== Testing Block Number Validation ===");

        weth.deposit{value: INITIAL_WETH_AMOUNT}();
        weth.transfer(address(bot), INITIAL_WETH_AMOUNT);

        // Use wrong block number (current + 1)
        bytes memory swapCalldata = abi.encodePacked(
            uint64(block.number + 1),  // Wrong block number
            uint8(1),
            address(wethUsdtPair),
            address(weth),
            uint256(INITIAL_WETH_AMOUNT),
            uint256(1000000)
        );

        // Should revert
        (bool success,) = address(bot).call(swapCalldata);
        require(success, "Should have reverted but succeeded");
    }

    /**
     * @notice Test 7: Test ownership restriction (should revert)
     */
    function testFail_NotOwner() public {
        console.log("\n=== Testing Ownership Restriction ===");

        // Try to call from non-owner address
        vm.prank(address(0x1234));
        bot.recoverToken(address(weth), 0);
    }

    /**
     * @notice Test 8: Gas usage measurement
     */
    function test_GasUsage() public {
        console.log("\n=== Measuring Gas Usage ===");

        weth.deposit{value: INITIAL_WETH_AMOUNT}();
        weth.transfer(address(bot), INITIAL_WETH_AMOUNT);

        IUniswapV2Pair pair = IUniswapV2Pair(wethUsdtPair);
        address token0 = pair.token0();
        uint8 zeroForOne = address(weth) == token0 ? 1 : 0;

        (uint112 reserve0, uint112 reserve1,) = pair.getReserves();
        uint256 reserveIn = zeroForOne == 1 ? reserve0 : reserve1;
        uint256 reserveOut = zeroForOne == 1 ? reserve1 : reserve0;
        uint256 expectedAmountOut = (INITIAL_WETH_AMOUNT * 997 * reserveOut) / (reserveIn * 1000 + INITIAL_WETH_AMOUNT * 997);

        bytes memory swapCalldata = abi.encodePacked(
            uint64(block.number),
            uint8(zeroForOne),
            address(pair),
            address(weth),
            uint256(INITIAL_WETH_AMOUNT),
            uint256(expectedAmountOut)
        );

        uint256 gasBefore = gasleft();
        (bool success,) = address(bot).call(swapCalldata);
        uint256 gasAfter = gasleft();

        require(success, "Swap failed");

        uint256 gasUsed = gasBefore - gasAfter;
        console.log("Gas used for single swap:", gasUsed);
        console.log("✓ Gas usage test completed");
    }
}
