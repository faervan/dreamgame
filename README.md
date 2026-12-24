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

# Credits
The color palette at [`assets/textures/palette-duel-1x.png`](assets/textures/palette-duel-1x.png) is taken from [https://lospec.com/palette-list/duel].
