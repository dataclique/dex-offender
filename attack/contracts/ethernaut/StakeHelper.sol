// SPDX-License-Identifier: MIT
pragma solidity ^0.8.0;

interface IERC20 {
    function deposit() external payable;
    function approve(address spender, uint256 amount) external returns (bool);
}

interface IStake {
    function StakeETH() external payable;
    function StakeWETH(uint256 amount) external returns (bool);
}

/// A second staker: its recorded stake stays in the pool while the pool
/// holds none of its ETH.
contract StakeHelper {
    function stakeTokens(address stake, address weth, uint256 amount) external payable {
        IERC20(weth).deposit{value: amount}();
        IERC20(weth).approve(stake, amount);
        IStake(stake).StakeWETH(amount);
    }

    function stakeEther(address stake) external payable {
        IStake(stake).StakeETH{value: msg.value}();
    }
}
