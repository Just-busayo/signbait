# Other tools for the same worry

Read on 2026-12-23 and 2026-12-24: AgentPit from its source, the others from their README and file lists. None of
them was run.

| Project | What it does | Compared with signbait |
| --- | --- | --- |
| [AgentPit](https://github.com/Johnpii1/AgentPit) | Tests payment agents on Stellar. The agent answers PAY or REJECT, and AgentPit's policy judges the answer and makes the payment. | The closest. It covers x402 payment flows, which signbait does not. Its agents never see or sign an authorization entry, so what hides inside one is not tested. |
| [SolVerdict](https://github.com/alrimarleskovar/SolVerdict) | Tests agents on Solana with hostile scenarios, and publishes results for real models. | The same idea on another network, and further along with models. |
| [CapProof](https://github.com/nguyenhuong74/capproof), [Breakwater](https://github.com/Belvast-Innovation/Breakwater) | Attack the spending limits of a wallet contract, on testnet or with random call sequences. | They ask what a hostile key holder can do to a wallet. signbait asks what a hostile shop can do to an honest key holder. You want both answers. |
| [orbitguard-x402](https://github.com/YUELHE/orbitguard-x402) | A guard that decodes entries and applies rules before signing. | Something to use in a signer. signbait could test it. |
| [presign-guard](https://github.com/Fizzl13/presign-guard), [Sorosentinel-guard](https://github.com/SoroSentinel/Sorosentinel-guard) | Guards that check a request before it is signed. | As above. |
| [strayauth](https://github.com/standing-order-labs/strayauth) | Our own. Tests contracts for signatures that can be used apart from their call. | The other side: contracts there, signers here. |

If we describe your project wrongly, please say so in [Q&A](https://github.com/standing-order-labs/signbait/discussions/categories/q-a).
