# Windows customization

This fork is based on the upstream tag in `customization/upstream-version`. It
does not follow upstream by itself: to take a newer upstream release, merge it
by hand, set the version in Cargo.toml and Cargo.lock above the last release,
and run the checks below.

To publish, run the **Windows release** workflow from the Actions tab. It
tests, builds, signs the checksums and publishes `v<version>` from Cargo.toml,
with the notes in `customization/release-notes.md`. It refuses a version that
is already published.

The updater uses fevegit/spotifast and the Ed25519 public key in
`assets/update-public-key.hex`. The private key belongs in the Actions secret
`UPDATE_SIGNING_KEY`. Never commit credentials or personal screenshots.

On Windows, run `python customization/visual-check.py PATH_TO_EXE` to compare
six demo views with the checked-in references. Use `--record` only after
reviewing intentional changes. Captures use a separate desktop without switching
the user's desktop. Demo artwork comes from seeded remote images and may fail
to load without network access.

Run `python customization/benchmark.py BASELINE CANDIDATE OUTPUT.json --gpu`
for three alternating samples per scenario, and seven where input is posted. The scroll scenario opens a 40 song
playlist, posts five Page Down and five Page Up presses on a fixed schedule,
and fails if the route is incomplete. The navigation scenario opens two
playlists in turn from the library. Results describe
synthetic demo activity. GPU counters may be unavailable and then remain null.
Real audio and Connect require an authenticated session and separate
verification.

Spotify is a trademark of Spotify AB. This fork is not an official Spotify
product.
