# How it works now

## teenytiny.c

- killAll - rust frees memory for me on panic with unwinding, so this shouldn't be necessary
- parse inputs
- print status messages
- create lexer, parser, emitter, ast

### Compilation steps:

1. Create lexer
2. Create emitter
3. Create ast with reference to lexer
4. Create parser with reference to lexer and ast
5. Run parser program - reads code, parses it, generates ast
6. Run ast check
7. Run ast emit
8. Write to file
- On error: clean up excess

## lex.h
- defines lexer struct
- defines tokentype (huge enum with all token types)
- defines token struct 
- defines keyword conversion from strings to tokentype (stupid)

## lex.c

- Creates lexer using source file
- Looks at individual characters and returns tokens
- Can read strings, numbers, symbols, and keywords

## parse.h

- defines parser
- parser builds the ast

## parse.c

- parses statements, calls ast methods to add them to the ast
- implements the grammar

## ast.h

- defines astnode, ast, symbol

## ast.c

- checks grammar rules
- prints errors on abort

# Things that can stay the same:

- The lexer should function the same way
- The emitter should function the same way
- The grammar should stay the same

# Major things I need to do differently:

- Compile to rust...?
- TokenType sucks. Enums with values can be better with rust.
- To make functions, I need a concept of scope. I need to build a two-pass compiler that creates a symbol table that stores the scope of symbols.
    - The symbol table includes any string that isn't a keyword. After the second pass, if anything isn't recognized, panic.
    - Functions need to be added to grammar.
    - String addition needs to be added.
    - Rather than having this subtype stuff, I should create an enum that stores the astnode as the value contained within the node.
    - Make a LOT of use of enums that contain values.
    - With passing strings as arguments to methods, if I want to implement string addition, I need to secretly add the string length to every function header.
- Consult the old code as minimally as possible.
- Plan how everything will connect before starting.
