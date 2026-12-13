build-app:
	cargo build --release --bin cascade
run-app:
	cargo run --release --bin cascade

install-app:
	cargo install --path cascade

check-recorder:
	cargo check -p cascade-cli
build-recorder:
	cargo build --release -p cascade-cli
run-recorder:
	cargo run --release -p cascade-cli -- $(file)

