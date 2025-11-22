# base64-85

Small CLI to encode or decode files using Base64 or Base85. Output goes to stdout unless an explicit file is provided.

## Build
- `cargo build --release`

## Usage
```
base64-85 [OPTIONS] --encode|--decode <INPUT>

Options:
  -e, --encode           Encode the input file
  -d, --decode           Decode the input file
  -a, --algorithm <ALG>  base64 (default) or base85
  -o, --output <PATH>    Optional output file (stdout if omitted)
  -h, --help             Print help
```
- `<INPUT>` is a file path. Use `/dev/stdin` to read from stdin if you want to pipe data in.

## Examples
- Encode a file as Base64 to stdout (default algorithm):
  ```
  echo -n "hello world" > message.txt
  base64-85 --encode message.txt
  ```

- Encode a file as Base85 and write to a file:
  ```
  base64-85 --encode --algorithm base85 --output encoded.txt message.txt
  ```

- Decode a Base64 file to stdout:
  ```
  base64-85 --decode encoded_base64.txt
  ```

- Decode a Base85 string piped via stdin into a file:
  ```
  printf "EclGF" | base64-85 --decode --algorithm base85 --output decoded.bin /dev/stdin
  ```

## Testing
- `cargo test`
