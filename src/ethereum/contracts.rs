use alloy::sol;

// ERC20 Token ABI
sol! {
    #[allow(missing_docs)]
    #[sol(rpc)]
    contract ERC20 {
        function balanceOf(address account) external view returns (uint256);
        function decimals() external view returns (uint8);
        function symbol() external view returns (string memory);
        function name() external view returns (string memory);
        function approve(address spender, uint256 amount) external returns (bool);
    }
}

// Uniswap V2 Router02 ABI
sol! {
    #[allow(missing_docs)]
    #[sol(rpc)]
    contract UniswapV2Router02 {
        function swapExactTokensForTokens(
            uint amountIn,
            uint amountOutMin,
            address[] calldata path,
            address to,
            uint deadline
        ) external returns (uint[] memory amounts);
        
        function getAmountsOut(uint amountIn, address[] calldata path)
            external view returns (uint[] memory amounts);
    }
}

// Uniswap V2 Factory ABI
sol! {
    #[allow(missing_docs)]
    #[sol(rpc)]
    contract UniswapV2Factory {
        function getPair(address tokenA, address tokenB)
            external view returns (address pair);
    }
}

// Uniswap V2 Pair ABI
sol! {
    #[allow(missing_docs)]
    #[sol(rpc)]
    contract UniswapV2Pair {
        function getReserves() external view returns (
            uint112 reserve0,
            uint112 reserve1,
            uint32 blockTimestampLast
        );
        function token0() external view returns (address);
        function token1() external view returns (address);
    }
}

