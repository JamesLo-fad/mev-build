#!/bin/bash

# Quick Start Guide - Interactive
# Helps you get started with the MEV Sandwich Bot

echo "╔════════════════════════════════════════════╗"
echo "║   MEV Sandwich Bot - Quick Start Guide    ║"
echo "╔════════════════════════════════════════════╗"
echo ""

# Check if we're in the right directory
if [ ! -f "Cargo.toml" ]; then
    echo "❌ Error: Please run from the mev-build directory"
    exit 1
fi

# Function to pause
pause() {
    echo ""
    read -p "Press Enter to continue..."
    echo ""
}

# Welcome
echo "Welcome! This guide will help you get started safely."
echo ""
echo "⚠️  IMPORTANT SAFETY REMINDERS:"
echo "   • This is educational software"
echo "   • Start with test wallet (not main funds)"
echo "   • Test on testnet first"
echo "   • Begin with small amounts (<0.5 ETH)"
echo "   • Competition is fierce (1-5% success rate)"
pause

# Step 1: Documentation
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "📚 STEP 1: Read Documentation (MANDATORY)"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""
echo "You MUST read these documents before proceeding:"
echo ""
echo "1. claude/SECURITY-AUDIT.md     ⚠️ CRITICAL - Security review"
echo "2. claude/INDEX.md               📖 Navigation guide"
echo "3. claude/STEP-BY-STEP-GUIDE.md 🚀 Main implementation guide"
echo ""
read -p "Have you read the SECURITY-AUDIT.md? (yes/no): " read_security

if [ "$read_security" != "yes" ]; then
    echo ""
    echo "❌ You MUST read the security audit first!"
    echo ""
    echo "Opening security audit now..."
    if command -v open &> /dev/null; then
        open claude/SECURITY-AUDIT.md
    elif command -v xdg-open &> /dev/null; then
        xdg-open claude/SECURITY-AUDIT.md
    else
        echo "Please read: claude/SECURITY-AUDIT.md"
    fi
    echo ""
    echo "Come back after reading!"
    exit 0
fi

pause

# Step 2: Environment
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "⚙️  STEP 2: Setup Environment"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

# Check if .env exists
if [ -f ".env" ]; then
    echo "✓ .env file already exists"
else
    echo "Creating .env from template..."
    cp .env.example .env
    chmod 600 .env
    echo "✓ .env file created"
fi

echo ""
echo "⚠️  You need to configure .env with:"
echo "   • Your RPC endpoints (node or provider)"
echo "   • Your private key (test wallet only!)"
echo "   • Flashbots identity key"
echo ""
read -p "Open .env for editing now? (yes/no): " edit_env

if [ "$edit_env" = "yes" ]; then
    if command -v nano &> /dev/null; then
        nano .env
    elif command -v vim &> /dev/null; then
        vim .env
    else
        echo "Please edit .env manually"
    fi
fi

pause

# Step 3: Prerequisites
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "🔧 STEP 3: Check Prerequisites"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

RUST_OK=false
FOUNDRY_OK=false

# Check Rust
if command -v cargo &> /dev/null; then
    echo "✓ Rust is installed: $(cargo --version)"
    RUST_OK=true
else
    echo "✗ Rust is NOT installed"
    echo ""
    echo "Install Rust:"
    echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    echo ""
fi

# Check Foundry
if command -v forge &> /dev/null; then
    echo "✓ Foundry is installed: $(forge --version | head -1)"
    FOUNDRY_OK=true
else
    echo "✗ Foundry is NOT installed"
    echo ""
    echo "Install Foundry:"
    echo "  curl -L https://foundry.paradigm.xyz | bash"
    echo "  foundryup"
    echo ""
fi

if [ "$RUST_OK" = false ] || [ "$FOUNDRY_OK" = false ]; then
    echo "❌ Please install missing prerequisites and run this script again"
    exit 1
fi

pause

# Step 4: Test Contracts
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "🧪 STEP 4: Test Smart Contracts"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""
echo "Testing smart contract compilation..."

cd contracts

# Initialize if needed
if [ ! -d "lib" ]; then
    echo "Installing Foundry dependencies..."
    forge install foundry-rs/forge-std --no-commit >/dev/null 2>&1
fi

# Build
if forge build >/dev/null 2>&1; then
    echo "✓ Smart contracts compile successfully"
else
    echo "✗ Compilation failed"
    echo ""
    echo "Try manually:"
    echo "  cd contracts && forge build"
    cd ..
    exit 1
fi

cd ..
pause

# Step 5: Next Steps
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "🎯 STEP 5: Next Actions"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""
echo "Your environment is set up! Here's what to do next:"
echo ""
echo "1. 📖 Read the implementation guide:"
echo "   open claude/STEP-BY-STEP-GUIDE.md"
echo ""
echo "2. 🧪 Deploy contract to TESTNET first:"
echo "   cd contracts"
echo "   forge create --rpc-url <testnet-rpc> \\"
echo "     --private-key \$PRIVATE_KEY src/Sandooo.sol:Sandooo"
echo ""
echo "3. 💻 Implement Rust code:"
echo "   # Copy from reference: github.com/solidquant/sandooo"
echo "   # See STEP-BY-STEP-GUIDE.md Section 4"
echo ""
echo "4. 🐛 Test in debug mode:"
echo "   DEBUG=true cargo run"
echo ""
echo "5. 🚀 Deploy to production (when ready):"
echo "   # Follow STEP-BY-STEP-GUIDE.md Section 7"
echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "📚 Documentation Reference:"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""
echo "• claude/INDEX.md              - Master index"
echo "• claude/SECURITY-AUDIT.md     - Security review"
echo "• claude/STEP-BY-STEP-GUIDE.md - Main guide"
echo "• claude/QUICK-REFERENCE.md    - Code patterns"
echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""
echo "✅ Setup complete! Good luck and build responsibly! 🚀"
echo ""
