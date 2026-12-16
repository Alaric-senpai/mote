# Release signing key

`update-public-key.txt` holds the public half of the Ed25519 key that signs
`latest.json`. The crate reads it at build time (`PUBLIC_KEY_TEXT`), so the key a
release is verified against is fixed into the binary and cannot be swapped after
the fact.

The private half never enters the repository. It belongs in the
`UPDATE_SIGNING_KEY` repository secret and in an offline backup, and it is used
only by the release workflow when it writes `latest.json.sig`.

## Generating the pair

```
cargo xtask keys generate-update-key
```

The command writes the public key to this directory and prints instructions for
storing the private key. Until it runs, the file above is a comment-only
placeholder: the application can still ask whether a newer release exists, but
it accepts no release because no key vouches for one. `mote_update::public_key`
reports that state as `UpdateError::NoSigningKey`.
