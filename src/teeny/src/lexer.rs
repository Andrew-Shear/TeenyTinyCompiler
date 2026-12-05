use std::fs;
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

#[derive(Debug)]
pub enum Token {
    EOF,
    NEWLNE,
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
    line_number: usize,
    curr_char: char
}

impl PartialEq for Token {
    fn eq(&self, other: &Self) -> bool {
        discriminant(self) == discriminant(other)
    }
}

impl Lexer {
    pub fn create(path: &str) -> Lexer {
        let mut l = Lexer{
            file: fs::read_to_string(path).expect("Unable to read file.").chars().collect(),
            curr_index: 0,
            line_number: 0,
            curr_char: ' '
        };
        if l.file.is_empty() {
            panic!("File is empty.");
        }
        l.curr_char = l.file[0];
        l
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
            self.curr_index += 1;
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
                Token::NEWLNE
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
                    Token::GTEQ
                } else {
                    panic!("expected !=, got !");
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
                    panic!("unknown character: {}", self.curr_char);
                }
            }
        };

        self.next_char();
        ret
    }

    fn read_string(&self) -> Token {
        Token::EOF
    }

    fn read_number(&self) -> Token {
        Token::EOF
    }

    fn read_symbol(&self) -> Token {
        Token::EOF
    }
}
