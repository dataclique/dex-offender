// SPDX-License-Identifier: MIT
pragma solidity ^0.8.0;

interface ICarousel {
    function setAnimalAndSpin(string calldata animal) external;
}

/// Spins the carousel many times in one transaction.
contract CarouselHelper {
    function spin(address carousel, uint256 times) external {
        for (uint256 i = 0; i < times; ++i) {
            ICarousel(carousel).setAnimalAndSpin("");
        }
    }
}
