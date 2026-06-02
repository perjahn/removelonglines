# RemoveLongLines - Rust CLI Application

A Rust command-line utility that filters lines from an input file based on prefix matching and character count threshold.

## Features

- Reads an input text file
- Loads line prefixes from a prefixes file
- Removes lines that **both**:
  1. Start with one of the specified prefixes
  2. Exceed the character count threshold
- Writes filtered output to a specified output file
- Fast, efficient processing using Rust

## Usage

```bash
./removelonglines <INPUT> <PREFIXES> <THRESHOLD> <OUTPUT>
```

### Arguments

- `INPUT` - Path to the input text file to filter
- `PREFIXES` - Path to text file containing prefixes (one per line)
- `THRESHOLD` - Integer specifying the character count threshold
- `OUTPUT` - Path to the output file for filtered lines

### Example

```bash
./removelonglines input.txt prefixes.txt 50 output.txt
```

This will read `input.txt`, remove lines that:
- Start with any prefix defined in `prefixes.txt`
- AND have more than 50 characters

The remaining lines are written to `output.txt`.

## Building

```bash
cargo build --release
```

The compiled binary will be at `target/release/removelonglines`.

## Example Files

### input.txt
```
This is a normal line
ERROR: Something went wrong with this system
WARNING: Be careful here
This is another short line
ERROR: A very long error message that exceeds the threshold
INFO: This is informational
```

### prefixes.txt
```
ERROR:
WARNING:
DEBUG:
```

### Running with threshold of 30
```bash
./removelonglines input.txt prefixes.txt 30 output.txt
```

### output.txt
```
This is a normal line
WARNING: Be careful here
This is another short line
INFO: This is informational
```

The long "ERROR" line was removed (matches prefix AND > 30 chars), while the short "WARNING" line was kept (matches prefix but ≤ 30 chars).
