# Kerf bug review

Reviewed against the working tree on 2026-12-03, after the `unwrap_push_or_consume(..)?` change. These are not counted as bugs:
- Unfinished features: `todo!()` reassignment, `if`/`while`/`return`, strings.
- Mixed `num`/`dec` expressions, such as `?x = 10.6 + 3;` being inferred as `Dec`. These are left to semantic analysis.
- Column numbering, which is intentional: the first column is 2, and tokens are reported at their last character.

Everything marked **Confirmed** was reproduced by building and running a copy of the current code.

## Fixed since the last review

- Parse errors are reported again. At top level, recovery works: `?x = ; ?y = ; 1;` reports both errors.
- A missing `}` is reported: `?f() {` gives `Expected '}'`.

## Still present

### 1. Panic when an error has consumed `Eof`, now reachable from top-level code (Confirmed)
`src/parser.rs:27`

```rust
let t = tokens.next().expect("EOF got through type check");
```

If the failing parser has already consumed the `Eof` token, or an inner recovery has, `next()` returns `None` and this panics. Because the error is now passed on to `parser()`, a plain incomplete expression at the end of a file is enough to trigger it:

```
1 +                     -> panic   (parse_expr consumes Eof as the bad token)
?f() { 1 +              -> panic
?f() { 1 + } ?y = ; 5;  -> panic   (see bug 3: inner recovery runs to Eof, then the outer one calls next() again)
```

Fix: `while let Some(t) = tokens.next() { ... }` and return `Err(e)` after the loop. Or don't consume `Eof` in `parse_expr`'s error path.

### 2. Each nesting level recovers again from the same error, so code after a block is skipped (Confirmed)
`src/parser.rs:26-34`, together with the `?` at lines 64/68/81 and at `parse_statements(tokens, true)?` in `parse_function_or_declare`

**Cause:** an error inside a function body is recovered once by every `unwrap_push_or_consume` on the way out, not just the innermost one:
1. The block's `unwrap_push_or_consume` skips to and consumes the block's `}`, then returns `Err(e)`.
2. `?` returns that error from the block's `parse_statements`, and then out of `parse_function_or_declare`.
3. The enclosing `unwrap_push_or_consume` (top level, `in_block == false`) gets the *same* error and skips again, up to the next `;`. That `;` belongs to the statement after the function.

So the statement after the function is silently dropped, along with any error in it:

```
?f() { ?x = ; } ?c = ;          -> only the error in f; `?c = ;` not reported
?f() { ?x = ; } ?c = 3; ?d = ;  -> `?c = 3;` silently skipped, then ?d's error reported
?f() { ?g() { ?a = ; } ?b = ; } ?c = ;  -> only ?a's error; ?b's and ?c's errors not reported
```

Fix: only the innermost level should skip tokens. Outer levels should pass the error on without consuming anything. The cleanest way is to push errors into a shared `&mut Vec<ParseError>` inside `parse_statements` and keep parsing, rather than returning them with `?`. That way the block keeps going and returns normally at its `}`.

### 3. Only the first error in a block is reported (Confirmed)
Inside a block, recovery skips straight to the block's `}`, so every later statement in that block is skipped and its errors are never reported:

```
?f() { ?a = ; ?b = ; }   -> only ?a's error
```

This also causes the panic in bug 1: when the bad token is the `}` itself (`?f() { 1 + } ...`), `parse_expr` has already consumed it, so the skip runs to `Eof`.

Fix: in a block, sync to `;` *or* `}`. On `;`, keep parsing the block; on `}`, end the block, and don't consume it if it was the offending token.

### 4. An error in a parameter list still gives an extra error (Confirmed)
Recovery at top level skips to the next `;`, so the rest of the parameter list is parsed as top-level code:

```
?f(1;)  -> Expected identifier or ')' ... AND Unexpected token in expression ... ')'
```
