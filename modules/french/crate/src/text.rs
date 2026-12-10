const COMPOSITIONS: [(char, char, char); 52] = [
    ('a', '\u{300}', '\u{e0}'),
    ('a', '\u{302}', '\u{e2}'),
    ('a', '\u{308}', '\u{e4}'),
    ('a', '\u{301}', '\u{e1}'),
    ('e', '\u{300}', '\u{e8}'),
    ('e', '\u{301}', '\u{e9}'),
    ('e', '\u{302}', '\u{ea}'),
    ('e', '\u{308}', '\u{eb}'),
    ('i', '\u{302}', '\u{ee}'),
    ('i', '\u{308}', '\u{ef}'),
    ('i', '\u{301}', '\u{ed}'),
    ('i', '\u{300}', '\u{ec}'),
    ('o', '\u{302}', '\u{f4}'),
    ('o', '\u{308}', '\u{f6}'),
    ('o', '\u{301}', '\u{f3}'),
    ('o', '\u{300}', '\u{f2}'),
    ('u', '\u{300}', '\u{f9}'),
    ('u', '\u{302}', '\u{fb}'),
    ('u', '\u{308}', '\u{fc}'),
    ('u', '\u{301}', '\u{fa}'),
    ('y', '\u{308}', '\u{ff}'),
    ('y', '\u{301}', '\u{fd}'),
    ('c', '\u{327}', '\u{e7}'),
    ('n', '\u{303}', '\u{f1}'),
    ('a', '\u{303}', '\u{e3}'),
    ('o', '\u{303}', '\u{f5}'),
    ('A', '\u{300}', '\u{c0}'),
    ('A', '\u{302}', '\u{c2}'),
    ('A', '\u{308}', '\u{c4}'),
    ('A', '\u{301}', '\u{c1}'),
    ('E', '\u{300}', '\u{c8}'),
    ('E', '\u{301}', '\u{c9}'),
    ('E', '\u{302}', '\u{ca}'),
    ('E', '\u{308}', '\u{cb}'),
    ('I', '\u{302}', '\u{ce}'),
    ('I', '\u{308}', '\u{cf}'),
    ('I', '\u{301}', '\u{cd}'),
    ('I', '\u{300}', '\u{cc}'),
    ('O', '\u{302}', '\u{d4}'),
    ('O', '\u{308}', '\u{d6}'),
    ('O', '\u{301}', '\u{d3}'),
    ('O', '\u{300}', '\u{d2}'),
    ('U', '\u{300}', '\u{d9}'),
    ('U', '\u{302}', '\u{db}'),
    ('U', '\u{308}', '\u{dc}'),
    ('U', '\u{301}', '\u{da}'),
    ('Y', '\u{308}', '\u{178}'),
    ('Y', '\u{301}', '\u{dd}'),
    ('C', '\u{327}', '\u{c7}'),
    ('N', '\u{303}', '\u{d1}'),
    ('A', '\u{303}', '\u{c3}'),
    ('O', '\u{303}', '\u{d5}'),
];

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ComposedText {
    pub text: Vec<char>,
    pub origin: Vec<usize>,
}

fn is_combining(character: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&character)
}

#[must_use]
pub fn compose_french(text: &[char]) -> ComposedText {
    let mut out = ComposedText {
        text: Vec::with_capacity(text.len()),
        origin: Vec::with_capacity(text.len()),
    };
    for (index, &character) in text.iter().enumerate() {
        if is_combining(character)
            && let Some(last) = out.text.last_mut()
            && let Some((_, _, composed)) = COMPOSITIONS
                .iter()
                .find(|(base, mark, _)| *base == *last && *mark == character)
        {
            *last = *composed;
            continue;
        }
        out.text.push(character);
        out.origin.push(index);
    }
    out
}

fn shifted(character: char, by: u32) -> char {
    char::from_u32(u32::from(character) + by).unwrap_or(character)
}

#[must_use]
pub fn lower_letter(character: char) -> char {
    let code = u32::from(character);
    if character.is_ascii_uppercase() || ((0xc0..=0xde).contains(&code) && code != 0xd7) {
        return shifted(character, 0x20);
    }
    match code {
        0x152 => '\u{153}',
        0x178 => '\u{ff}',
        _ if ((0x100..=0x137).contains(&code) || (0x14a..=0x177).contains(&code))
            && code % 2 == 0 =>
        {
            shifted(character, 1)
        }
        _ if ((0x139..=0x148).contains(&code) || (0x179..=0x17e).contains(&code))
            && code % 2 == 1 =>
        {
            shifted(character, 1)
        }
        _ => character,
    }
}

#[must_use]
pub fn base_letter(character: char) -> char {
    match character {
        '\u{e0}'..='\u{e5}' => 'a',
        '\u{c0}'..='\u{c5}' => 'A',
        '\u{e7}' => 'c',
        '\u{c7}' => 'C',
        '\u{e8}'..='\u{eb}' => 'e',
        '\u{c8}'..='\u{cb}' => 'E',
        '\u{ec}'..='\u{ef}' => 'i',
        '\u{cc}'..='\u{cf}' => 'I',
        '\u{f1}' => 'n',
        '\u{d1}' => 'N',
        '\u{f2}'..='\u{f6}' => 'o',
        '\u{d2}'..='\u{d6}' => 'O',
        '\u{f9}'..='\u{fc}' => 'u',
        '\u{d9}'..='\u{dc}' => 'U',
        '\u{fd}' | '\u{ff}' => 'y',
        '\u{dd}' | '\u{178}' => 'Y',
        _ => character,
    }
}

#[must_use]
pub fn is_space_char(character: char) -> bool {
    matches!(
        character,
        ' ' | '\t' | '\n' | '\r' | '\u{a0}' | '\u{202f}' | '\u{2009}'
    )
}

#[must_use]
pub fn is_punctuation(character: char) -> bool {
    matches!(
        character,
        '.' | ','
            | ';'
            | ':'
            | '!'
            | '?'
            | '"'
            | '('
            | ')'
            | '\u{ab}'
            | '\u{bb}'
            | '\u{bf}'
            | '\u{a1}'
            | '\u{2026}'
            | '\u{201c}'
            | '\u{201d}'
            | '\u{2013}'
            | '\u{2014}'
    )
}

#[must_use]
pub fn is_apostrophe(character: char) -> bool {
    matches!(character, '\'' | '\u{2019}' | '\u{2018}' | '\u{2bc}')
}

#[must_use]
pub fn is_hyphen(character: char) -> bool {
    matches!(character, '-' | '\u{2010}' | '\u{2011}')
}

#[must_use]
pub fn is_vowel(character: char) -> bool {
    matches!(
        base_letter(lower_letter(character)),
        'a' | 'e' | 'i' | 'o' | 'u' | 'y' | '\u{153}' | '\u{e6}'
    )
}
