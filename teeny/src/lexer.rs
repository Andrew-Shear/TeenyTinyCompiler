use std::mem::discriminant;

#[derive(Debug, Default)]
pub enum Token<'a> {
    #[default]
    EOF,
    NEWLINE,
	EQ,
	PLUS,
	MINUS,
	ASTERISK,
	SLASH,
	EQEQ,
	NOTEQ,
	LT,
	LTEQ,
	GT,
	GTEQ,
	LEFTPAREN,
	RIGHTPAREN,
    COMMA,
    INT(isize),
    FLOAT(f32),
    STRING(&'a[char]),
    IDENT(&'a[char]),
	LABEL,
	GOTO,
	PRINT,
	INPUT,
	LET,
	IF,
	THEN,
	ELSEIF,
	ELSE,
	ENDIF,
	WHILE,
	REPEAT,
	ENDWHILE,
	FOR,
	TO,
	ENDFOR,
	INTK,
	FLOATK,
    STRINGK,
	BOOLK,
	TRUE,
	FALSE,
    FUNCTION,
    ENDFUNCTION
}

pub struct Lexer<'a> {
    file: &'a [char],
    curr_index: usize,
    pub line_number: usize,
    curr_char: char
}

impl PartialEq for Token<'_> {
    fn eq(&self, other: &Self) -> bool {
        discriminant(self) == discriminant(other)
    }
}

impl<'a> Lexer<'a> {
    pub fn create(file: &'a [char]) -> Self {
        let mut l = Lexer{
            file,
            curr_index: 0,
            line_number: 0,
            curr_char: ' '
        };
        if l.file.is_empty() {
            l.abort("File is empty.");
        }

        l.curr_char = l.file[0];
        l
    }

    fn abort(&self, message: &str) -> ! {
        println!("ERROR AT LINE #{}:", self.line_number);
        println!("{message}");
        panic!();
    }

    fn next_char(&mut self) {
        self.curr_index += 1;
        if self.curr_index >= self.file.len() {
            // EOF
            self.curr_char = '\0';
        } else {
            self.curr_char = self.file[self.curr_index];
        }
    }


    fn peek(&self) -> char {
        if self.curr_index + 1 >= self.file.len() {
            return '\0';
        }
        self.file[self.curr_index+1]
    }

    pub fn get_token(&mut self) -> Token<'a> {
        while self.curr_char == ' ' ||
            self.curr_char == '\t' ||
            self.curr_char == '\r' {
            self.next_char();
        }

        if self.curr_char == '#' {
            // comment
            while self.curr_char != '\n' {
                self.next_char();
            }
        }

        match self.curr_char {
            '+' => {
                self.next_char();
                Token::PLUS
            },
            '-' => {
                self.next_char();
                Token::MINUS
            },
            '*' => {
                self.next_char();
                Token::ASTERISK
            },
            '/' => {
                self.next_char();
                Token::SLASH
            },
            '(' => {
                self.next_char();
                Token::LEFTPAREN
            },
            ')' => {
                self.next_char();
                Token::RIGHTPAREN
            },
            '\0' => {
                self.next_char();
                Token::EOF
            },
            '\n' => {
                self.line_number += 1;
                self.next_char();
                Token::NEWLINE
            }
            '=' => {
                if self.peek() == '=' {
                    self.next_char();
                    self.next_char();
                    Token::EQEQ
                } else {
                    self.next_char();
                    Token::EQ
                }
            },
            '>' => {
                if self.peek() == '=' {
                    self.next_char();
                    self.next_char();
                    Token::GTEQ
                } else {
                    self.next_char();
                    Token::GT
                }
            },
            '<' => {
                if self.peek() == '=' {
                    self.next_char();
                    self.next_char();
                    Token::LTEQ
                } else {
                    self.next_char();
                    Token::LT
                }
            },
            '!' => {
                if self.peek() == '=' {
                    self.next_char();
                    self.next_char();
                    Token::NOTEQ
                } else {
                    self.abort("expected !=, got !")
                }
            },
            '"' => {
                self.next_char();
                self.read_string()
            }
            _ => {
                if self.curr_char.is_ascii_digit() {
                    self.read_number()
                } else if self.curr_char.is_ascii_alphabetic() {
                    self.read_symbol()
                } else {
                    self.abort(format!("unknown character: {}", self.curr_char).as_str())
                }
            }
        }
    }

    fn read_string(&mut self) -> Token<'a> {
        // curr_char is the first character of the string
        let start_pos = self.curr_index;
        while self.curr_char != '"' {
            if self.curr_char == '\r' || self.curr_char == '\n' || self.curr_char == '\t' || self.curr_char == '\\' || self.curr_char == '%' {
                self.abort("Illegal character in string.");
            }
            self.next_char();
        }

        // curr_char is a ", which will be parsed by get_token
        self.next_char();
        Token::STRING(&self.file[start_pos..self.curr_index-1])
    }

    fn read_number(&mut self) -> Token<'a> {
        let start_pos = self.curr_index;
        while self.peek().is_ascii_digit() {
            self.next_char();
        }

        if self.peek() != '.' {
            self.next_char();
            let num: String = self.file[start_pos..self.curr_index].iter().collect();
            return Token::INT(num.parse().unwrap());
        }

        self.next_char();
        if !self.peek().is_ascii_digit() {
            self.abort("Illegal character after decimal in number.");
        }
        while self.peek().is_ascii_digit() {
            self.next_char();
        }

        self.next_char();
        let num: String = self.file[start_pos..self.curr_index].iter().collect();
        Token::FLOAT(num.parse().unwrap())
    }

    fn read_symbol(&mut self) -> Token<'a> {
        let start_pos = self.curr_index;
        while self.peek().is_ascii_alphanumeric() {
            self.next_char();
        }

        self.next_char();
        let ret = &self.file[start_pos..self.curr_index];
        Token::IDENT(ret)
    }
}
