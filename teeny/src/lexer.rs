use std::mem::discriminant;

#[derive(Debug)]
pub enum Keyword {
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
	INT,
	FLOAT,
    STRING,
	BOOL,
	TRUE,
	FALSE,
    FUNCTION,
    ENDFUNCTION
}

#[derive(Debug, Default)]
pub enum Token {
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
    INT(isize),
    FLOAT(f32),
    STRING(String),
    IDENT(String),
    KEYWORD(Keyword),
}

pub struct Lexer {
    file: Vec<char>,
    curr_index: usize,
    pub line_number: usize,
    curr_char: char
}

impl PartialEq for Token {
    fn eq(&self, other: &Self) -> bool {
        discriminant(self) == discriminant(other)
    }
}

impl Lexer {
    pub fn create(file: Vec<char>) -> Lexer {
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

    // it "returns" a token because rust fucking sucks
    fn abort(&self, message: &str) -> Token {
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

    pub fn get_token(&mut self) -> Token {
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

        let ret = match self.curr_char {
            '+' => Token::PLUS,
            '-' => Token::MINUS,
            '*' => Token::ASTERISK,
            '/' => Token::SLASH,
            '(' => Token::LEFTPAREN,
            ')' => Token::RIGHTPAREN,
            '\0' => Token::EOF,
            '\n' => {
                self.line_number += 1;
                Token::NEWLINE
            }
            '=' => {
                if self.peek() == '=' {
                    self.next_char();
                    Token::EQEQ
                } else {
                    Token::EQ
                }
            },
            '>' => {
                if self.peek() == '=' {
                    self.next_char();
                    Token::GTEQ
                } else {
                    Token::GT
                }
            },
            '<' => {
                if self.peek() == '=' {
                    self.next_char();
                    Token::LTEQ
                } else {
                    Token::LT
                }
            },
            '!' => {
                if self.peek() == '=' {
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
        };

        self.next_char();
        ret
    }

    fn read_string(&mut self) -> Token {
        // curr_char is the first character of the string
        let start_pos = self.curr_index;
        while self.curr_char != '"' {
            if self.curr_char == '\r' || self.curr_char == '\n' || self.curr_char == '\t' || self.curr_char == '\\' || self.curr_char == '%' {
                self.abort("Illegal character in string.");
            }
            self.next_char();
        }

        // curr_char is a ", which will be parsed by get_token
        Token::STRING(self.file[start_pos..self.curr_index].iter().collect())
    }

    fn read_number(&mut self) -> Token {
        let start_pos = self.curr_index;
        while self.peek().is_ascii_digit() {
            self.next_char();
        }

        if self.peek() != '.' {
            let num: String = self.file[start_pos..self.curr_index+1].iter().collect();
            return Token::INT(num.parse().unwrap());
        }

        self.next_char();
        if !self.peek().is_ascii_digit() {
            self.abort("Illegal character after decimal in number.");
        }
        while self.peek().is_ascii_digit() {
            self.next_char();
        }

        let num: String = self.file[start_pos..self.curr_index+1].iter().collect();
        Token::FLOAT(num.parse().unwrap())
    }

    fn read_symbol(&mut self) -> Token {
        let start_pos = self.curr_index;
        while self.peek().is_ascii_alphanumeric() {
            self.next_char();
        }

        let ret: String = self.file[start_pos..self.curr_index+1].iter().collect();
        Token::IDENT(ret)
    }
}
