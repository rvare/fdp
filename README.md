# fdp

`fdp` is a simple utility that formats a pathname string.

## Quickstart

```text
Usage: fdp [OPTION] [INPUT]
```

When given no options and no input, the default behavior is to use the current path, and reverse the slashes.

When given an input and no option, convert the slashes of the given path string to their opposite.

The following is the list of options you can use with `fdp`:

- `-b` or `--backslash`: Convert to back-slash.
- `-d` or `--remove-letter`: Remove drive letter.
- `-e` or `--escaped`: Convert to use escaped backslashes
- `-f` or `--forward`: Convert to forward-slash.
- `-r` or `--reverse`: Reverse all slashes to their opposite.
- `-h` or `--help`: Show help information.
- `-v` or `--version`: Show version number.

These options can be used with or without an input.

## Why this exists

I created this utility to easily reformat path strings in Windows.
Path strings in Windows use back-slashes instead of forward-slashes, but most programming languages, libraries, and applications expect forward-slashes.
This utility is to easily create those path strings without having to reformat them by hand.

