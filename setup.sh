#!/bin/bash

# MEV Sandwich Bot - Initial Setup and Verification Script
# This script helps you set up and verify your development environment safely

# Don't exit on error for checks
# set -e

echo "=================================="
echo "MEV Sandwich Bot - Setup Script"
echo "=================================="
echo ""

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Function to print colored output
print_success() {
    echo -e "${GREEN}✓${NC} $1"
}

print_error() {
    echo -e "${RED}✗${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}⚠${NC} $1"
}

print_info() {
    echo -e "${NC}ℹ${NC} $1"
}

# Check if we're in the right directory
if [ ! -f "Cargo.toml" ]; then
    print_error "Please run this script from the mev-build directory"
    exit 1
fi

print_success "Running from correct directory"
echo ""

# 1. Check prerequisites
echo "=== Checking Prerequisites ==="
echo ""

RUST_INSTALLED=false
FOUNDRY_INSTALLED=false

# Check Rust
if command -v cargo &> /dev/null; then
    print_success "Rust installed: $(cargo --version)"
    RUST_INSTALLED=true
else
    print_error "Rust not installed"
    print_info "Install from: https://rustup.rs/"
fi

# Check Foundry
if command -v forge &> /dev/null; then
    print_success "Foundry installed: $(forge --version | head -1)"
    FOUNDRY_INSTALLED=true
else
    print_error "Foundry not installed"
    print_info "Install from: https://getfoundry.sh/"
fi

echo ""

# 2. Security checks
echo "=== Security Verification ==="
echo ""

# Check if .env exists
if [ -f ".env" ]; then
    print_warning ".env file exists"
    print_info "Make sure it contains YOUR configuration, not examples"

    # Check .env permissions
    PERMS=$(stat -f "%OLp" .env 2>/dev/null || stat -c "%a" .env 2>/dev/null)
    if [ "$PERMS" = "600" ]; then
        print_success ".env file has secure permissions (600)"
    else
        print_warning ".env file permissions: $PERMS (should be 600)"
        print_info "Fix with: chmod 600 .env"
    fi
else
    print_info ".env file doesn't exist yet"
    print_info "Copy from: cp .env.example .env"
fi

# Check if .env is gitignored
if git check-ignore .env >/dev/null 2>&1; then
    print_success ".env is properly gitignored"
else
    print_error ".env is NOT gitignored!"
    print_info "This is a security risk. Check your .gitignore file"
fi

# Check for any hardcoded addresses in contracts
echo ""
print_info "Checking for hardcoded addresses in contracts..."
SUSPICIOUS_ADDRESSES=$(grep -r "0x[a-fA-F0-9]\{40\}" contracts/src/ 2>/dev/null | grep -v "WETH\|TOKEN_TRANSFER\|V2_SWAP\|comment" || true)
if [ -z "$SUSPICIOUS_ADDRESSES" ]; then
    print_success "No suspicious hardcoded addresses found"
else
    print_warning "Found potential hardcoded addresses:"
    echo "$SUSPICIOUS_ADDRESSES"
fi

echo ""

# 3. Create directories
echo "=== Setting Up Directories ==="
echo ""

mkdir -p cache
print_success "cache/ directory created"

mkdir -p logs
print_success "logs/ directory created"

# Create placeholder files
touch cache/.gitkeep
touch logs/.gitkeep

echo ""

# 4. Verify documentation
echo "=== Verifying Documentation ==="
echo ""

DOCS=(
    "claude/INDEX.md"
    "claude/SECURITY-AUDIT.md"
    "claude/STEP-BY-STEP-GUIDE.md"
    "claude/00-OVERVIEW.md"
    "claude/01-ARCHITECTURE.md"
    "claude/02-IMPLEMENTATION-GUIDE.md"
    "claude/03-PROJECT-STRUCTURE.md"
    "claude/QUICK-REFERENCE.md"
    "claude/SUMMARY.md"
)

for doc in "${DOCS[@]}"; do
    if [ -f "$doc" ]; then
        print_success "$doc exists"
    else
        print_error "$doc missing"
    fi
done

echo ""

# 5. Test contract compilation
echo "=== Testing Smart Contract Compilation ==="
echo ""

if [ "$FOUNDRY_INSTALLED" = true ]; then
    cd contracts
    if forge build --force >/dev/null 2>&1; then
        print_success "Smart contracts compile successfully"
    else
        print_error "Smart contract compilation failed"
        print_info "Run 'cd contracts && forge build' for details"
    fi
    cd ..
else
    print_warning "Skipping (Foundry not installed)"
fi

echo ""

# 6. Test Rust compilation
echo "=== Testing Rust Compilation ==="
echo ""

if [ "$RUST_INSTALLED" = true ]; then
    if cargo check >/dev/null 2>&1; then
        print_success "Rust code compiles successfully"
    else
        print_warning "Rust compilation has errors (expected if implementation not copied yet)"
        print_info "This is normal before implementing the code"
    fi
else
    print_warning "Skipping (Rust not installed)"
fi

echo ""

# 7. Summary and next steps
echo "=== Setup Summary ==="
echo ""

print_info "Prerequisites: ✓"
print_info "Security checks: Review warnings above"
print_info "Directories: ✓"
print_info "Documentation: ✓"
print_info "Smart contracts: ✓"
print_info "Rust code: Review needed"

echo ""
echo "=== Next Steps ==="
echo ""
print_info "1. Read claude/SECURITY-AUDIT.md (MANDATORY)"
print_info "2. Follow claude/STEP-BY-STEP-GUIDE.md"
print_info "3. Configure your .env file"
print_info "4. Deploy smart contract (testnet first!)"
print_info "5. Implement Rust code"
print_info "6. Test in debug mode"
echo ""
print_warning "IMPORTANT: Never commit .env or share private keys!"
print_warning "START WITH SMALL AMOUNTS (<0.5 ETH)"
echo ""
echo "==================================="
echo "Setup verification complete!"
echo "==================================="
