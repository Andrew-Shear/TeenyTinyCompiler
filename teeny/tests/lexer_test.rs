use teeny::lexer::{Token, Lexer};

fn test(symbols: &str, answers: &[Token]) {
    let symb: Vec<char> = symbols.chars().collect();
    let mut l = Lexer::create(&symb);

    for tok in answers {
        assert_eq!(*tok, l.get_token());
    }
}

#[test]
fn basic_test() {
    let symbols: Vec<char> = "+-=/*+ - = / *".chars().collect();
    let answers = [Token::PLUS, Token::MINUS, Token::EQ, Token::SLASH, Token::ASTERISK, Token::PLUS, Token::MINUS, Token::EQ, Token::SLASH, Token::ASTERISK];
    let mut l = Lexer::create(&symbols);

    for tok in answers {
        assert_eq!(tok, l.get_token());
    }
}

#[test]
fn number_test() {
    let symbols: Vec<char> = "1 2>3-5.35 66.7".chars().collect();
    let answers = [Token::INT(1), Token::INT(2), Token::GT, Token::INT(3), Token::MINUS, Token::FLOAT(5.35), Token::FLOAT(66.7)];
    let mut l = Lexer::create(&symbols);

    for tok in answers {
        let l_token = l.get_token();
        assert_eq!(tok, l_token);
        if let Token::INT(num) = tok {
            let Token::INT(num2) = l_token else {
                panic!("l_token was not an INT when it should have been.");
            };
            assert_eq!(num, num2);
        }

        if let Token::FLOAT(num) = tok {
            let Token::FLOAT(num2) = l_token else {
                panic!("l_token was not an INT when it should have been.");
            };
            assert_eq!(num, num2);
        }
    }
}

#[test]
fn string_test() {
    let symbols: Vec<char> = "\"stringabc\"+-\" \" \"\"".chars().collect();
    let str1: Vec<char> = "stringabc".chars().collect();
    let str2: Vec<char> = " ".chars().collect();
    let str3: Vec<char> = "".chars().collect();
    let answers = [Token::STRING(&str1), Token::PLUS, Token::MINUS, Token::STRING(&str2), Token::STRING(&str3)];
    let mut l = Lexer::create(&symbols);

    for tok in answers {
        let l_token = l.get_token();
        assert_eq!(tok, l_token);
        if let Token::STRING(str1) = tok {
            let Token::STRING(str2) = l_token else {
                panic!("l_token was not a STRING when it should have been.");
            };
            assert_eq!(str1, str2);
        }
    }
}

#[test]
fn symbol_test() {
    let symbols: Vec<char> = "abc+cde=dcf1 123".chars().collect();
    let str1: Vec<char> = "abc".chars().collect();
    let str2: Vec<char> = "cde".chars().collect();
    let str3: Vec<char> = "dcf1".chars().collect();
    let answers = [Token::IDENT(&str1), Token::PLUS, Token::IDENT(&str2), Token::EQ, Token::IDENT(&str3), Token::INT(123)];
    let mut l = Lexer::create(&symbols);

    for tok in answers {
        let l_token = l.get_token();
        assert_eq!(tok, l_token);
        if let Token::STRING(str1) = tok {
            let Token::STRING(str2) = l_token else {
                panic!("l_token was not a STRING when it should have been.");
            };
            assert_eq!(str1, str2);
        }
    }
}

#[test]
fn complex_test() {
    let symbols: Vec<char> = "\"\"4.53a<<====6a\"abcy\"!=a>=".chars().collect();
    let str1: Vec<char> = "".chars().collect();
    let str2: Vec<char> = "a".chars().collect();
    let str3: Vec<char> = "abcy".chars().collect();
    let answers = [Token::STRING(&str1), Token::FLOAT(4.53), Token::IDENT(&str2), Token::LT, Token::LTEQ, Token::EQEQ, Token::EQ, Token::INT(6), Token::IDENT(&str2), Token::STRING(&str3), Token::NOTEQ, Token::IDENT(&str2), Token::GTEQ];
    let mut l = Lexer::create(&symbols);

    for tok in answers {
        assert_eq!(tok, l.get_token());
    }
}

#[test]
#[should_panic]
fn panics() {
    let symbols: Vec<char> = "4.abc".chars().collect();
    let mut l = Lexer::create(&symbols);
    l.get_token();
}

