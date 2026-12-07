# Chain models for CTF players

Background for learning smart-contract security through the CTF suites in this
repository. Written against the three ecosystems the tracks cover: Ethereum
(Ethernaut, Damn Vulnerable DeFi, Paradigm CTF), Solana (Ackee Bootcamp), and
Sui (lets-ctf, mysten-ctf, move-over-ctf). No level-specific hints — the suites
provide their own progressive material.

## The one-line mental model

|             | EVM                               | Solana                                  | Sui                                         |
| ----------- | --------------------------------- | --------------------------------------- | ------------------------------------------- |
| Code lives  | one contract, one address         | one program, one address                | one package (module bundle), one address    |
| State lives | the contract's own storage trie   | separate accounts, owned by the program | separate objects, each with an intrinsic ID |
| Writes      | only the code at that address     | only the owning program                 | only the module defining the object's type  |
| State IDs   | computed (slot maps, keccak keys) | derived (PDAs) or keypair               | minted (UID at creation)                    |
| Parallelism | none — global ordering            | account-level                           | object-level                                |

## The same primitive three ways: an escrow

A depositor locks a token with a beneficiary; a condition decides who claims.
Defi in miniature: custody, state ownership, conditional transfer.

### EVM — code and state are fused

```solidity
contract Escrow {
    mapping(uint => Escrow_) escrows; // slot: keccak(id . slot)
    struct Escrow_ { address depositor; address beneficiary; uint amount; bool released; }
    uint nextId;
}
```

- The mapping lives **inside** the contract. There is no handle to "escrow #7" —
  there is a storage slot whose address is `keccak(7, slot_of(escrows))`,
  computed by the EVM. You call `release(7)` and the code walks its own trie.
- One contract holds **all** escrows. Every call on any escrow hits the same
  execution context, so state access serializes globally; two unrelated releases
  in one block cannot be proven independent.
- Reentrancy falls out of this shape: control transfers mid-mutation
  (`token.transfer` calling back into `Escrow`) because code and storage are
  co-located and mutable in place. Checks-effects-interactions and locks are the
  standard mitigations.
- Upgrades need proxies: swap the code address, keep the storage slots — itself
  evidence that code and data are only conventionally separate.

### Solana — code is one account, state is a population of accounts

```rust
#[program]
mod escrow {
    pub fn init(ctx: Context<Init>, amount: u64) -> Result<()> {
        let e = &mut ctx.accounts.escrow; // a PDA account
        e.depositor = ctx.accounts.depositor.key();
        e.beneficiary = ...; e.amount = amount; e.released = false;
    }
    pub fn release(ctx: Context<Release>) -> Result<()> {
        let e = &mut ctx.accounts.escrow;
        require!(!e.released, AlreadyReleased);
        anchor_spl::token::transfer(...)?; // CPI
        e.released = true;
    }
}
```

- `init` creates a fresh account at
  `Pubkey::find_program_address(&[b"escrow", depositor, seed], program_id)` —
  the derivation **is** the lookup. Escrow #7 is a real, rent-paid address owned
  by the escrow program.
- The program is stateless; all state lives in accounts it owns. The runtime
  schedules transactions by **touched account set**: two releases touching
  different escrow accounts execute in parallel. That is why this model exists.
- Reads are three checks, one decode: address → `owner == program` → 8-byte
  discriminator tag → decode the remainder as the type. Writes go through the
  program only; the callee of a CPI cannot write the caller's accounts (owner
  check), which is why reentrancy is structurally absent.
- The cost: rent on every account, account-size caps, and the account confusion
  / fake-account / closed-account-revival problem classes that Anchor's typed
  wrappers and `init` constraints exist to prevent.

### Sui — state is objects with intrinsic identity

```move
module escrow::escrow {
    public struct LockedCoin<phantom T> has key, store {
        id: UID,             // globally unique, assigned at creation
        depositor: address,
        beneficiary: address,
        coin: Coin<T>,       // the value is INSIDE the object
        released: bool,
    }
    public fun lock<T>(coin: Coin<T>, beneficiary: address, ctx: &mut TxContext): LockedCoin<T> { /* ... */ }
    public fun release<T>(e: LockedCoin<T>) { /* consumes e, moves the inner Coin out */ }
}
```

- No derivation, no registry: `object::new(ctx)` mints a **UID**. Objects are
  addressed by that ID; ownership is a first-class field (owned by an address,
  or `shared`).
- **The value is inside the object.** Escrow custody is not a claim (EVM) or
  authority over a foreign token account (Solana) — the `Coin` is moved _into_
  the struct, and releasing is a by-value move out. Double-spend requires two
  objects holding the same coin, which the object model makes structurally
  impossible at the ledger level.
- Parallelism is **object-granular**: independence is proven by disjoint
  input/output object IDs. `shared` objects break the pure-ownership story and
  get sequenced — that is why owned-vs-shared matters for fees and latency, and
  why designs keep state owned wherever possible.

## Where the token actually is during escrow

|        | custody answer                                                                         |
| ------ | -------------------------------------------------------------------------------------- |
| EVM    | an entry in the token contract's mapping — escrow holds a _claim_                      |
| Solana | in a token account whose authority is an escrow PDA — escrow holds _signing authority_ |
| Sui    | inside the escrow object — escrow holds _the object itself_                            |

## What to hunt for in audits, per chain

Generic vulnerability classes — the suites exercise these, and the level
authors' own write-ups cover the specifics.

### EVM

- Reentrancy across external calls (state mutated before effects land)
- Access control on privileged functions; missing onlyOwner / role checks
- Arithmetic edge cases (pre-0.8 overflow, rounding direction)
- Unchecked low-level calls and return values
- Oracle manipulation and TWAP assumptions
- Storage collisions (proxies, uninitialized implementations)
- Front-running / MEV surface: anything that depends on ordering

### Solana

- Account substitution: passing a different account where the program expected a
  specific one; missing owner checks; missing discriminator validation
- Signer validation: instructions trusting a writable account instead of a real
  signature
- PDA seed collisions or non-canonical bumps
- Initialization front-running on `init`-style instructions without Anchor
  constraints
- CPI confusion: calling into a fake program address
- Account closing and revival: re-creating closed accounts to replay state

### Sui

- Type confusion: moving values across types via `public transfer` where the
  struct's abilities allow more than intended
- Capability patterns: missing `Capability`/witness gating on sensitive entry
  points
- Shared-object semantics: assuming ownership where `shared` grants anyone
  access
- Wrapping attacks: wrapping an object to strip or forge its provenance

## Further reading

### Ethereum resources

- Practice: [Run the Ethereum track](ethereum.md#practice).
- Reference: [Solidity documentation](https://docs.soliditylang.org/) and the
  [EVM opcode reference](https://www.evm.codes/).
- Challenges: [Ethernaut](https://ethernaut.openzeppelin.com/),
  [Damn Vulnerable DeFi](https://www.damnvulnerabledefi.xyz/), and
  [Paradigm CTF 2023](https://github.com/paradigmxyz/paradigm-ctf-2023).

### Solana resources

- Practice: [Run the Solana track](solana.md#playing) or
  [read program state with typed bindings](solana.md#reading-program-state).
- Reference: [Accounts](https://solana.com/docs/core/accounts),
  [program-derived addresses](https://solana.com/docs/core/pda),
  [Sealevel’s parallel execution design](https://medium.com/solana-labs/sealevel-parallel-processing-thousands-of-smart-contracts-cd0a0d0c6),
  and the [Anchor framework](https://www.anchor-lang.com/).
- Challenges:
  [Ackee Solana Auditors Bootcamp](https://github.com/Ackee-Blockchain/Solana-Auditors-Bootcamp).

### Sui resources

- Reference:
  [Sui object ownership](https://docs.sui.io/concepts/object-ownership) and
  [The Move Book](https://move-book.com/).
