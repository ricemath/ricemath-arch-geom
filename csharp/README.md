# archgeom, for C# and .NET

## Not callable

- `error_kind`: turns a status code into a kind; the assembly does this inside the exception, so no code reaches you.
- `error_kind_name`: turns a kind into its name; use the `ErrorKind` enum and `ToString()` instead.
