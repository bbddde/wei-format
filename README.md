# wei-format

Formats an unsigned wei amount as an ether-denominated decimal string. The conversion uses integer division and a fixed 18-digit fractional field, so no floating-point rounding is introduced.

    cargo run --quiet -- 1234500000000000000

The command prints `1.2345`.

Input must contain only ASCII digits and fit in `u128`; invalid input exits with status 2. Leading zeroes are accepted.

No external crates are used.
