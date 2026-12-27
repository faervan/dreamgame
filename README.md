## Building

### Alpine
```

apk add \
	git \
	rustup \
	pkgconf \
	clang \
	libxkbcommon-dev \
	libxkbcommon-static
rustup-init -y
. "$HOME/.cargo/env"
git clone https://github.com/faervan/dreamgame.git
cd dreamgame
# Or use the just recipes
cargo build --release -p dreamgame_game --no-default-features
```

## Development
`wgsl-analyzer` expects the bevy source repository to be located next to this one,
as specified in `wesl.toml`.
That is because `wgsl-analyzer` does not yet support fetching libraries automatically,
see [https://github.com/wgsl-analyzer/wgsl-analyzer#bevy]

# Credits
The color palette at [`assets/textures/palette-duel-1x.png`](assets/textures/palette-duel-1x.png) is taken from [https://lospec.com/palette-list/duel].
