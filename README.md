# OrbitEscrow

Milestone escrow for freelancers and AI agents on Stellar (Soroban).
Built for Stellar Hacks: Full Orbit.

Freelance/bounty payouts get stuck when trust is one-sided: the worker
delivers first and hopes to be paid, or the client pays first and hopes for
delivery. OrbitEscrow locks the payment in a contract with no admin key —
funds can only move to the payee on payer release, or back to the payer
after the deadline.

## Contract

`contracts/orbit-escrow/src/lib.rs` — functions: `create`, `fund`,
`release`, `refund`, `cancel`, `get`. Safety: no admin, only payer can
release, refund only after deadline, hard cap 10,000 tokens/escrow,
event on every transition.

## Testnet proof (23 Dec 2026)

- Contract: `CAR44KCIPADJ73M2AJ7GOWRELT5M4XLOUQM4LGJ2BRMXJRILN3IWBOF3`
- Deploy tx: `89b267be6bdcfc20fb8c98f010655e843d0c2e66e9894260ba603065b17118c2`
- create (10 XLM escrow #0): `cdc4055ceb213bfba875d6d71bdc803842a775091ec2b6b5eedabc7b2758ea86`
- fund: `1f82f27fe84d18b9c895203226a8650d99ec4dd5e9a71a2876715401bb4f80d5`
- release: `149471a6216807e48ffc33d7d390562d385905daa67c878514d4d3fc8e48dfc6`

## Run

```sh
# Rust 1.97.1 (rust-toolchain.toml) + stellar-cli 30.1.0
cargo test
stellar contract build
stellar contract deploy --wasm target/wasm32v1-none/release/orbit_escrow.wasm \
  --source-account <identity> --network testnet --alias orbit-escrow
```

Note: in this VM the stellar binary cannot reach the testnet RPC through
the egress proxy, so `scripts/rpc-relay.mjs` forwards
`http://127.0.0.1:18787` to the public testnet RPC; pass
`--rpc-url http://127.0.0.1:18787 --network-passphrase 'Test SDF Network ; September 2015'`.

## Demo

`demo/index.html` — static page with the live testnet contract and the full
create → fund → release transaction trail (Stellar Expert links).
