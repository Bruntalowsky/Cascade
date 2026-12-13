# Video encoding

### For Linux and Windows

You can download `cascade-cli` from [releasses](https://github.com/Bruntalowsky/Cascade/releases)

### For macOS

To encode video you need to install `rust` and `ffmpeg`.

Then compile the cascade-cli: `make build-recorder`

It will compile cascade-cli, from now on it is used as a command line tool

To encode a test.mid file run `./target/release/cascade-cli ./test.mid`

Video will be outputted to `./out` directory
