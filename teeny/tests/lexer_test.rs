use teeny::lexer::{Token, Lexer};

#[test]
fn basic_test() {
    let symbols: Vec<char> = "+-=/*+ - = / *".chars().collect();
    let answers = [Token::PLUS, Token::MINUS, Token::EQ, Token::SLASH, Token::ASTERISK, Token::PLUS, Token::MINUS, Token::EQ, Token::SLASH, Token::ASTERISK];
    let mut l = Lexer::create(symbols);

    for tok in answers {
        assert_eq!(tok, l.get_token());
    }
}

#[test]
fn number_test() {
    let symbols: Vec<char> = "1 2>3-5.35 66.7".chars().collect();
    let answers = [Token::INT(1), Token::INT(2), Token::GT, Token::INT(3), Token::MINUS, Token::FLOAT(5.35), Token::FLOAT(66.7)];
    let mut l = Lexer::create(symbols);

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
    let answers = [Token::STRING(String::from("stringabc")), Token::PLUS, Token::MINUS, Token::STRING(String::from(" ")), Token::STRING(String::from(""))];
    let mut l = Lexer::create(symbols);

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
    let answers = [Token::IDENT(String::from("abc")), Token::PLUS, Token::IDENT(String::from("cde")), Token::EQ, Token::IDENT(String::from("dcf1")), Token::INT(123)];
    let mut l = Lexer::create(symbols);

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
    let answers = [Token::STRING(String::from("")), Token::FLOAT(4.53), Token::IDENT(String::from("a")), Token::LT, Token::LTEQ, Token::EQEQ, Token::EQ, Token::INT(6), Token::IDENT(String::from("a")), Token::STRING(String::from("abcy")), Token::NOTEQ, Token::IDENT(String::from("a")), Token::GTEQ];
    let mut l = Lexer::create(symbols);

    for tok in answers {
        assert_eq!(tok, l.get_token());
    }
}

#[test]
#[should_panic]
fn panics() {
    let symbols: Vec<char> = "4.abc".chars().collect();
    let mut l = Lexer::create(symbols);
    l.get_token();
}

