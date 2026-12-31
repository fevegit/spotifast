# Windows customization

The upstream stable tag is recorded in customization/upstream-version. The
custom version adds 100 to the upstream patch number to distinguish its release
from upstream tags. The scheduled workflow merges only stable releases and
stops on conflicts or failed checks. Resolve conflicts on main and rerun it.

The updater uses fevegit/spotifast and the Ed25519 public key in
assets/update-public-key.hex. The private key is stored in the repository
Actions secret UPDATE_SIGNING_KEY. Rotate the key and ship the new public key
through a separately trusted installation if the secret is lost. No Spotify
credentials or user configuration belong in this repository.

The screenshot gate compares the demo home against customization/home.png.
It requires a Windows runner with a working OpenGL desktop. The benchmark
script records process CPU time, peak working set, available GPU engine
counters and capture completion time with a fixed delay. Run it on the same
machine with identical display settings for both builds.

The Spotify mark is sourced from https://cdn.simpleicons.org/spotify/1ED760.
Spotify is a trademark of Spotify AB. This personal customization is not an
official Spotify product.
