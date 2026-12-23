# Hydra

Balance a batch of prompts across trusted Ollama workers with a shared work queue.

## Try it

Install stable Rust and run from the repository root.

```sh
printf 'Name a moon\nName a star\n' | cargo run -- qwen2.5:0.5b 127.0.0.1:11434
```

Pass more host:port arguments for other machines with the same model installed. Use loopback or private tunnels only. Workers pull the next job as they finish. JSON lines include input IDs, worker, answer and elapsed time. Any failed job yields a nonzero exit. This distributes independent requests, not model layers. No automatic discovery or encryption.

## Development

Run `cargo test` for regression checks and `cargo run -- --help` for this guide. MIT licensed.
