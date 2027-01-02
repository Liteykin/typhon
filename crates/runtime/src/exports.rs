//! The functions of the runtime that compiled code calls.
//!
//! The table below has all of them, with the types that [`Routine`] promises. Compiled code
//! promises that an argument is what its type says, and that it has an owner for as long as the
//! routine runs. Behind this table, they are ordinary functions of Rust.

use crate::convention::compiled;
use crate::errors::{Exception, Kind};
use crate::files::Stream;
use crate::hashes::passwords;
use crate::lists::List;
use crate::objects::Ref;
use crate::text::Text;
use crate::unicode::letters;
use crate::word::Word;
use crate::{
    Context, barriers, bytes, bzip, calls, checksums, codecs, contents, context, copies, deflated, ends, errors, files,
    floats, format, hashes, json, keys, large, lists, lzma, machine, maps, math, memos, numbers, objects, options,
    packed, patterns, pickling, pretty, printable, processes, quoted, shortened, signals, sorting, system, text, texts,
    unpickling, views, word, zstd,
};
#[cfg(unix)]
use crate::{direct, events, languages, records, shared, sockets};
use typhon_abi::Routine;

/// Declares routines. LLVM's code calls them by name, and other code finds their addresses in the
/// context. The runtime itself calls them by this name as well, so the function behind each routine
/// has a single caller and is inlined into it.
macro_rules! exports {
    (
        $($routine:ident = $module:ident::$function:ident($($name:ident: $ty:ty),*) $(-> $returns:ty)?;)*
        $(#[cfg($system:ident)] {
            $($special:ident = $owner:ident::$method:ident($($own:ident: $kind:ty),*) $(-> $result:ty)?;)*
        })*
    ) => {
        $(export! { $routine = $module::$function($($name: $ty),*) $(-> $returns)? })*
        $($(
            #[cfg($system)]
            export! { $special = $owner::$method($($own: $kind),*) $(-> $result)? }
            #[cfg(not($system))]
            export! { $special = calls::miss() }
        )*)*

        /// The address of a routine.
        pub fn address(routine: Routine) -> usize {
            let function = match routine {
                $(Routine::$routine => $routine as *const (),)*
                $($(Routine::$special => $special as *const (),)*)*
                Routine::New => new_object as *const (),
                Routine::ListNew => new_list as *const (),
                Routine::PrintText => print_text as *const (),
                Routine::WordParse => parse as *const (),
                // These also need the address that they are called from, or a way to show such
                // places. A finished program has its own versions, see `standalone.rs`.
                Routine::Fail => machine::fail as *const (),
                Routine::Throw => machine::throw as *const (),
                Routine::Note => machine::note as *const (),
                Routine::Forget => machine::forget as *const (),
                Routine::ErrorTrace => machine::error_trace as *const (),
            };
            function as usize
        }
    };
}

macro_rules! export {
    ($routine:ident = $module:ident::$function:ident($($name:ident: $ty:ty),*) $(-> $returns:ty)?) => {
        compiled! {
            #[allow(non_snake_case)]
            #[unsafe(export_name = concat!("typhon_", stringify!($routine)))]
            pub extern fn $routine(cx: &mut Context $(, $name: $ty)*) $(-> $returns)? {
                if const { Routine::$routine.finds_circles() } {
                    objects::find_circles_if_many(cx);
                }
                $module::$function(cx $(, $name)*)
            }
        }
    };
}

exports! {
    MapNew = maps::new(shape: usize, count: i64) -> Ref;
    MapFindInt = maps::find_int(map: Ref, key: i64) -> i64;
    MapFindRaw = maps::find_raw(map: Ref, key: i64) -> i64;
    MapFindText = maps::find_text(map: Ref, key: Ref) -> i64;
    MapFindParts = maps::find_parts(map: Ref, a: i64, b: i64, c: i64) -> i64;
    MapFindObject = maps::find_object(map: Ref, key: Ref) -> i64;
    MapFindOther = maps::find_other(map: Ref, key: Ref) -> i64;
    MapFindWord = maps::find_word(map: Ref, key: Word) -> i64;
    MapPlaceWord = maps::place_word(map: Ref, key: Word) -> i64;
    MapTakeWord = maps::take_word(map: Ref, key: Word) -> i64;
    MapFindWords = maps::find_words(map: Ref, a: Word, b: Word, c: Word) -> i64;
    MapPlaceWords = maps::place_words(map: Ref, a: Word, b: Word, c: Word) -> i64;
    MapTakeWords = maps::take_words(map: Ref, a: Word, b: Word, c: Word) -> i64;
    MapPlaceInt = maps::place_int(map: Ref, key: i64) -> i64;
    MapPlaceRaw = maps::place_raw(map: Ref, key: i64) -> i64;
    MapPlaceText = maps::place_text(map: Ref, key: Ref) -> i64;
    MapPlaceParts = maps::place_parts(map: Ref, a: i64, b: i64, c: i64) -> i64;
    MapPlaceObject = maps::place_object(map: Ref, key: Ref) -> i64;
    MapTakeInt = maps::take_int(map: Ref, key: i64) -> i64;
    MapTakeRaw = maps::take_raw(map: Ref, key: i64) -> i64;
    MapTakeText = maps::take_text(map: Ref, key: Ref) -> i64;
    MapTakeParts = maps::take_parts(map: Ref, a: i64, b: i64, c: i64) -> i64;
    MapTakeObject = maps::take_object(map: Ref, key: Ref) -> i64;
    MapTakeOther = maps::take_other(map: Ref, key: Ref) -> i64;
    MapTakeAny = maps::take_any(object: Ref) -> i64;
    FloatBits = maps::float_bits(number: f64) -> i64;
    HashInt = maps::hash_of_int(number: i64) -> i64;
    HashWord = maps::hash_of_word(number: Word) -> i64;
    HashGiven = maps::hash_given(number: i64) -> i64;
    HashGivenWord = maps::hash_given_word(number: Word) -> i64;
    HashFloat = maps::hash_of_float(number: f64) -> i64;
    HashObject = maps::hash_of_object(object: Ref) -> i64;
    PlaceOf = maps::place_of(object: Ref) -> i64;
    SameFunction = keys::same_function(a: Ref, b: Ref) -> i64;
    HashPart = maps::hash_part(all: i64, part: i64) -> i64;
    HashEnd = maps::hash_end(all: i64, count: i64) -> i64;
    MapTidy = maps::tidy(object: Ref);
    MapReserve = maps::reserve(object: Ref, more: i64);
    MapClear = maps::clear(object: Ref);
    MapCopy = maps::copy(object: Ref) -> Ref;
    MapMerge = maps::merge(object: Ref, more: Ref);
    SetCombine = maps::combine(a: Ref, b: Ref, how: i64) -> Ref;
    SetReduce = maps::reduce(set: Ref, other: Ref, how: i64);
    SetCompare = maps::compare_sets(a: Ref, b: Ref, how: i64) -> i64;
    NoKey = maps::no_key(key: Text);

    NamesFit = options::names_fit(options: Ref, about: Text, count: i64);

    IntBits = word::bits(value: i64) -> i64;
    WordBits = word::bits_of_word(value: Word) -> i64;
    WordAdd = word::add(a: Word, b: Word) -> Word;
    WordSub = word::subtract(a: Word, b: Word) -> Word;
    WordMul = word::multiply(a: Word, b: Word) -> Word;
    WordFloorDiv = word::floor_divide(a: Word, b: Word) -> Word;
    WordMod = word::remainder(a: Word, b: Word) -> Word;
    WordAnd = word::and(a: Word, b: Word) -> Word;
    WordOr = word::or(a: Word, b: Word) -> Word;
    WordXor = word::xor(a: Word, b: Word) -> Word;
    WordShl = word::shift_left(a: Word, places: Word) -> Word;
    WordShr = word::shift_right(a: Word, places: Word) -> Word;
    WordPower = word::power(base: Word, exponent: Word) -> Word;
    WordAbsolute = word::absolute(a: Word) -> Word;
    WordBitLength = word::bit_length(a: Word) -> i64;
    WordBitCount = word::bit_count(a: Word) -> i64;
    WordCompare = word::compare(a: Word, b: Word) -> i64;
    WordCompareFloat = word::compare_float(a: Word, b: f64) -> i64;
    WordToFloat = word::to_float(a: Word) -> f64;
    WordRatio = word::ratio(a: Word, b: Word) -> f64;
    WordTruncate = word::truncate(value: f64) -> Word;
    WordRangeLength = word::range_length(low: Word, high: Word, step: Word) -> Word;
    WordPrint = word::print(value: Word, tail: u64);
    WordPair = word::pair(high: i64, low: i64) -> Word;
    WordNew = word::new(value: i64) -> Word;
    WordInto = word::into(value: Word) -> i64;
    WordKeep = word::keep(value: Word);
    WordDrop = word::drop(value: Word);
    WordAnswer = word::answer(value: i64) -> Word;
    WordGive = word::give(value: Word) -> i64;
    WordLoad = word::load(index: usize, value: i64) -> Word;
    WordStore = word::store(index: usize, value: Word) -> i64;
    WordClamp = word::clamp(value: Word) -> i64;
    WordFit = word::fit(value: Word, failure: usize) -> i64;

    PrintString = format::print_string(value: Text, tail: u64);
    PrintQuoted = format::print_quoted(value: Text, how: i64);
    FormatInt = format::format_int(value: i64, how: i64, width: i64, unused: i64);
    FormatWord = format::format_word(value: Word, how: i64, width: i64, unused: i64);
    FormatFloat = format::format_float(value: f64, how: i64, width: i64, precision: i64);
    FormatText = format::format_text(value: Text, how: i64, width: i64, precision: i64);
    RoundTo = format::round_to(value: f64, places: i64) -> f64;
    RoundPlain = format::round_plain(value: f64, places: i64) -> f64;

    Letter = text::letter(code: i64) -> Ref;
    TextCode = text::code(text: Text, place: usize) -> i64;
    TextAdd = text::add(first: Text, second: Text) -> Ref;
    TextPush = text::push(text: Text, code: i64) -> Ref;
    TextRepeat = text::repeat(text: Text, times: i64) -> Ref;
    TextSlice = text::slice(text: Text, start: i64, stop: i64, step: i64) -> Ref;
    TextEqual = text::equal(a: Text, b: Text) -> i64;
    TextCompare = text::compare(a: Text, b: Text) -> i64;
    TextStart = text::start();
    TextEnd = text::end() -> Ref;
    TextJoin = text::join(between: Text, list: List) -> Ref;

    TextHas = texts::has(text: Text, part: Text) -> i64;
    NotTrue = texts::not_true(message: Text);
    TextFind = texts::find_part(text: Text, part: Text, start: i64, stop: i64) -> i64;
    TextFindLast = texts::find_last_part(text: Text, part: Text, start: i64, stop: i64) -> i64;
    TextCount = texts::count(text: Text, part: Text, start: i64, stop: i64) -> i64;
    TextStarts = texts::starts(text: Text, part: Text, start: i64, stop: i64) -> i64;
    TextEnds = texts::ends(text: Text, part: Text, start: i64, stop: i64) -> i64;
    TextStrip = texts::strip(text: Text, letters: Text, sides: i64) -> Ref;
    TextWithoutStart = texts::without_start(text: Text, part: Text) -> Ref;
    TextWithoutEnd = texts::without_end(text: Text, part: Text) -> Ref;
    TextSplit = texts::split(text: Text, separator: Text, most: i64, shape: usize) -> Ref;
    TextSplitLast = texts::split_last(text: Text, separator: Text, most: i64, shape: usize) -> Ref;
    ErrorArguments = texts::error_arguments(text: Text, shown: Text, shape: usize) -> Ref;
    TextLines = texts::lines(text: Text, keep_ends: i64, shape: usize) -> Ref;
    TextPartition = texts::partition(text: Text, separator: Text, last: i64) -> Ref;
    TextReplace = texts::replace(text: Text, old: Text, by: Text, most: i64) -> Ref;
    LetterProperty = letters::property(code: i64, section: i64) -> i64;
    LetterNumber = letters::number(code: i64, is_old: i64, kind: i64) -> f64;
    LetterBlock = letters::block(code: i64) -> Ref;
    LetterParts = letters::decomposition(code: i64) -> Ref;
    LetterName = letters::name(code: i64) -> Ref;
    LetterCalled = letters::called(name: Text) -> Ref;
    LettersNormal = letters::normal(given: Text, form: i64) -> Ref;
    LettersTogether = letters::clusters(given: Text) -> Ref;
    TextUpper = texts::upper(text: Text) -> Ref;
    TextLower = texts::lower(text: Text) -> Ref;
    TextFold = texts::fold(text: Text) -> Ref;
    TextSwap = texts::swap_case(text: Text) -> Ref;
    TextTitle = texts::title(text: Text) -> Ref;
    TextCapitalize = texts::capitalize(text: Text) -> Ref;
    TextPad = texts::pad(text: Text, width: i64, fill: Text, sides: i64) -> Ref;
    TextZeros = texts::zeros(text: Text, width: i64) -> Ref;
    TextTabs = texts::expand_tabs(text: Text, size: i64) -> Ref;
    TextIsAlnum = texts::is_alnum(text: Text) -> i64;
    TextIsAlpha = texts::is_alpha(text: Text) -> i64;
    TextIsAscii = texts::is_ascii(text: Text) -> i64;
    TextIsDecimal = texts::is_decimal(text: Text) -> i64;
    TextIsDigit = texts::is_digit(text: Text) -> i64;
    TextIsIdentifier = texts::is_identifier(text: Text) -> i64;
    TextIsLower = texts::is_lower(text: Text) -> i64;
    TextIsNumeric = texts::is_numeric(text: Text) -> i64;
    TextIsPrintable = texts::is_printable(text: Text) -> i64;
    TextIsSpace = texts::is_all_space(text: Text) -> i64;
    TextIsTitle = texts::is_title(text: Text) -> i64;
    TextIsUpper = texts::is_upper(text: Text) -> i64;
    NotOneLetter = texts::not_one_letter(length: i64);
    TextToInt = texts::to_int(text: Text, base: i64, is_quiet: i64) -> i64;
    WordOfText = texts::to_word(text: Text, base: i64) -> Word;
    TextToFloat = texts::to_float(text: Text, is_quiet: i64) -> f64;

    TextInput = files::input(prompt: Text) -> Ref;
    FileOpen = files::open(owner: Ref, path: Text, mode: Text) -> i64;
    FileOpenWith = files::open_with(owner: Ref, path: Text, mode: Text, buffering: i64, encoding: Text, errors: Text, lines: Text) -> i64;
    FileAdopt = files::adopt(owner: Ref, handle: i64) -> i64;
    FileLends = files::lend(file: Stream);
    FileRead = files::read(file: Stream, count: i64) -> Ref;
    FileLine = files::line(file: Stream, limit: i64) -> Ref;
    FileWrite = files::write(file: Stream, text: Text);
    FileAsBytes = files::as_bytes(file: Stream);
    FileReadBytes = files::read_bytes(file: Stream, count: i64) -> Ref;
    FileLineBytes = files::line_of_bytes(file: Stream, limit: i64) -> Ref;
    FilePeek = files::peek(file: Stream) -> Ref;
    FileWriteBytes = files::write_bytes(file: Stream, data: List);
    FileFlush = files::flush(file: Stream);
    FileClose = files::close(file: Stream);
    FileSeek = files::seek(file: Stream, offset: i64, whence: i64) -> i64;
    FileTell = files::tell(file: Stream) -> i64;
    FileChange = files::change(file: Stream, encoding: Text, errors: Text, lines: Text, by_line: i64);
    FileCut = files::cut(file: Stream, size: i64) -> i64;
    FileDelete = files::delete_later(file: Stream, path: Text, with_close: i64);
    FileEnd = files::end(owner: Ref);
    FileNumber = files::number_of(file: Stream) -> i64;
    FileIsTerminal = files::is_terminal(file: Stream) -> i64;
    SysArguments = files::count_arguments() -> i64;
    SysArgument = files::argument(index: i64) -> Ref;
    SysPlatform = files::platform() -> Ref;

    PrintInt = numbers::print_int(value: i64, tail: u64);
    PrintBool = numbers::print_bool(value: i64, tail: u64);
    Ratio = numbers::ratio(a: i64, b: i64) -> f64;
    PowerInts = numbers::power_ints(base: i64, exponent: i64) -> i64;
    FloorDivide = numbers::floor_divide(a: f64, b: f64) -> f64;
    Remainder = numbers::remainder(a: f64, b: f64) -> f64;
    PowerFloats = numbers::power_floats(base: f64, exponent: f64) -> f64;
    PowerPlain = numbers::power_plain(base: f64, exponent: f64) -> f64;
    CompareMixed = numbers::compare_mixed(a: i64, b: f64) -> i64;
    RangeLength = numbers::range_length(low: i64, high: i64, step: i64) -> i64;

    PrintFloat = floats::print_float(value: f64, tail: u64);

    WordGet = large::get(object: Ref, number: i64) -> Word;
    WordSet = large::set(object: Ref, word: Word) -> i64;
    WordExtra = large::extra(part: usize, number: i64) -> Word;
    WordMore = large::more(part: usize, word: Word) -> i64;

    NewEmpty = objects::new_empty(shape: usize) -> Ref;
    Ready = objects::ready(shape: usize) -> Ref;
    Keep = objects::keep(object: Ref);
    Drop = objects::drop_object(object: Ref);
    Dropped = objects::dropped(object: Ref);

    JsonWrite = json::write(list: Ref, how: i64, indent: Text, comma: Text, colon: Text, classes: Text) -> Ref;
    JsonRest = json::rest() -> Ref;
    JsonStarts = json::starts(how: i64, indent: Text, comma: Text, colon: Text, classes: Text) -> i64;
    JsonGoesOn = json::goes_on(number: i64, values: Ref) -> i64;
    JsonTake = json::take(number: i64, into: List);
    JsonFails = json::fails(number: i64);
    JsonEnds = json::ends(number: i64);
    JsonRead = json::read(text: Text, list: Ref, wanted: Text) -> i64;
    JsonParts = json::parts(text: Text, start: i64, is_strict: i64, kinds: List, texts: List) -> i64;

    PickleWrite = pickling::write(list: List, protocol: i64, memo: i64, types: Text) -> Ref;
    PickleRead = unpickling::read(data: List, into: List, memo: i64, types: Text) -> Ref;
    PickleStarts = memos::starts() -> i64;
    PickleEnds = memos::ends(memo: i64);

    BytesOf = bytes::of_text(text: Text, is_utf8: i64) -> Ref;
    BytesText = bytes::to_text(data: List, start: i64, end: i64, is_utf8: i64) -> Ref;
    BytesTaken = bytes::taken(data: List) -> Ref;
    BytesFault = bytes::fault(data: List, start: i64) -> i64;
    CodecNumber = codecs::encoding(name: Text) -> i64;
    CodecEncode = codecs::encode(text: Text, codec: i64, errors: Text) -> Ref;
    CodecDecode = codecs::decode(data: List, codec: i64, errors: Text) -> Ref;
    CodecUnfit = codecs::unfit(text: Text, codec: i64) -> Ref;
    CodecWrong = codecs::wrong(data: List, codec: i64) -> Ref;
    BytesViews = views::count(data: Ref, change: i64) -> i64;
    BytesOwners = views::owners(view: Ref) -> i64;
    BytesFind = bytes::find(data: List, part: List, start: i64, end: i64, is_last: i64) -> i64;

    PrettyWrite = pretty::write(list: Ref, step: i64, width: i64, depth: i64, how: i64, classes: Text) -> Ref;
    ShortWrite = shortened::write(list: Ref, limits: Text, fill: Text, indent: Text) -> Ref;

    Checksum = checksums::checksum(kind: i64, data: List, now: i64) -> i64;
    LettersOf = printable::encode(data: List, alphabet: List, is_padded: i64) -> Ref;
    LettersHex = printable::hex(data: List) -> Ref;
    LettersQuote = quoted::write(data: List, wanted: i64) -> Ref;
    LettersUnquote = quoted::read(data: List, is_header: i64) -> Ref;
    LettersOfAscii = printable::encode_ascii85(data: List, alphabet: List, folds: i64) -> Ref;
    LettersPlaces = printable::places(alphabet: List, is_long: i64) -> Ref;
    LettersRead = printable::decode(base: i64, data: List, from: i64, places: List, to: List, at: i64) -> i64;
    LettersReadHex = printable::decode_hex(data: List, from: i64, to: List, at: i64) -> i64;
    LettersWrap = printable::wrap(text: List, first: i64, width: i64, end: i64) -> Ref;
    DigestStart = hashes::start(kind: i64, to: List, parameters: List);
    DigestMd5 = hashes::md5(kind: i64, state: List, data: List, result: List);
    DigestSha1 = hashes::sha1(kind: i64, state: List, data: List, result: List);
    DigestSha256 = hashes::sha256(kind: i64, state: List, data: List, result: List);
    DigestSha512 = hashes::sha512(kind: i64, state: List, data: List, result: List);
    DigestSha3 = hashes::sha3(kind: i64, state: List, data: List, result: List);
    DigestBlake2b = hashes::blake2b(kind: i64, state: List, data: List, result: List);
    DigestBlake2s = hashes::blake2s(kind: i64, state: List, data: List, result: List);
    DigestRipemd160 = hashes::ripemd160(kind: i64, state: List, data: List, result: List);
    DigestSm3 = hashes::sm3(kind: i64, state: List, data: List, result: List);
    DigestMd5Sha1 = hashes::md5_sha1(kind: i64, state: List, data: List, result: List);
    DigestStretch = passwords::stretch(kind: i64, sized: i64, secret: List, salt: List, rounds: i64, size: i64) -> Ref;
    DigestFill = passwords::scrypt(secret: List, salt: List, count: i64, blocks: i64, lanes: i64, size: i64) -> Ref;

    BzipRuns = bzip::runs(numbers: List, data: List, block: List, most: i64, is_last: i64) -> i64;
    BzipTurn = bzip::turn(block: List, room: List) -> i64;
    BzipFront = bzip::front(block: List, symbols: List, uses: List);
    BzipKinds = bzip::kinds(symbols: List, sizes: List, kinds: List, uses: List);
    BzipWrite = bzip::write(numbers: List, symbols: List, kinds: List, codes: List, out: List);
    BzipTable = bzip::table(sizes: List, tables: List, which: i64);
    BzipSymbols = bzip::symbols(
        numbers: List, input: List, kinds: List, tables: List, recent: List, block: List
    ) -> i64;
    BzipOutput = bzip::output(numbers: List, block: List, out: List, most: i64);
    DeflateTable = deflated::table(sizes: List, alphabet: i64, first_bits: i64, table: List) -> i64;
    DeflateSymbols = deflated::symbols(numbers: List, data: List, out: List, letters: List, distances: List) -> i64;
    DeflateLongest = deflated::longest(
        window: List, before: List, start: i64, at: i64, best: i64, limits: i64
    ) -> i64;
    DeflateUses = deflated::uses(symbols: List, uses: List);
    DeflateWrite = deflated::write(numbers: List, symbols: List, codes: List, out: List);
    LzmaSize = lzma::size(settings: List, expected: i64) -> i64;
    LzmaWrite = lzma::write(state: List, settings: List, data: List, expected: i64, is_last: i64) -> Ref;
    LzmaHead = lzma::head() -> i64;
    LzmaRead = lzma::read(numbers: List, state: List, data: List, end: i64, until: i64, may_end: i64) -> i64;
    LzmaDelta = lzma::delta(data: List, before: List, is_back: i64) -> Ref;
    ZstdSize = zstd::size(settings: List) -> i64;
    ZstdStart = zstd::start(state: List, tables: List) -> i64;
    ZstdRead = zstd::read(state: List, data: List, from: i64, end: i64, at: i64, most: i64) -> i64;
    ZstdSum = zstd::sum(state: List, data: List) -> i64;
    ZstdLearn = zstd::learn(state: List, settings: List, data: List, repeats: List);
    ZstdWrite = zstd::write(state: List, settings: List, data: List, mode: i64) -> Ref;
    ZstdPackedSum = zstd::packed_sum(state: List) -> i64;

    StructRead = packed::read(data: List, at: i64, size: i64, is_signed: i64, is_little: i64) -> i64;
    StructReadFloat = packed::read_float(data: List, at: i64, size: i64, is_little: i64) -> f64;
    StructWrite = packed::write(to: List, at: i64, size: i64, is_little: i64, value: i64);
    StructWriteFloat = packed::write_float(to: List, at: i64, size: i64, is_little: i64, value: f64) -> i64;

    PatternRead = patterns::read(pattern: Text, flags: i64, into: List) -> Ref;
    PatternUnpack = patterns::unpack(packed: Text, into: List);
    PatternFind = patterns::find(code: List, text: Text, start: i64, end: i64, how: i64, into: List) -> i64;
    PatternPart = patterns::part(text: Text, from: i64, to: i64) -> Ref;
    PatternPlace = patterns::place(text: Text, at: i64, is_byte: i64) -> i64;
    PatternTake = patterns::take(text: Text, places: List, first: i64, count: i64, other: Ref, into: List, form: Text);

    ObjectCopy = copies::copy(object: Ref) -> Ref;
    TupleAs = copies::tuple_as(tuple: Ref, shape: usize, form: i64) -> Ref;
    ObjectDeepCopy = copies::deep_copy(object: Ref) -> Ref;

    ListZeros = lists::zeros(shape: usize, length: i64) -> Ref;
    ListGrow = lists::grow(list: List);
    ListOpen = lists::open_gap(list: List, index: i64) -> i64;
    ListLast = lists::move_last(list: List, index: i64);
    ListExtend = lists::extend(list: List, other: List);
    ListBecome = objects::become_other(object: Ref, shape: i64);
    ListCopy = lists::copy(list: List, shape: i64) -> Ref;
    ListConcat = lists::concat(first: List, second: List) -> Ref;
    ListRepeat = lists::repeat(list: List, times: i64) -> Ref;
    ListReplace = lists::replace(list: List, more: Ref, start: i64, stop: i64, step: i64);
    ListClear = lists::clear(list: List);
    ListReverse = lists::reverse(list: List);
    ListHide = lists::hide(list: List) -> Ref;
    ListShow = lists::show(list: List, hidden: List) -> bool;
    ListHasInt = lists::has_int(list: List, wanted: i64, start: i64, stop: i64) -> i64;
    ListHasWord = lists::has_word(list: List, wanted: Word, start: i64, stop: i64) -> i64;
    ListHasFloat = lists::has_float(list: List, wanted: f64, start: i64, stop: i64) -> i64;
    ListHasObject = lists::has_object(list: List, wanted: Ref, start: i64, stop: i64) -> i64;
    ListSum = lists::sum(list: List, start: f64) -> f64;
    SumEnd = lists::sum_end(sum: f64, lost: f64) -> f64;
    ListSlice = lists::slice(list: List, start: i64, stop: i64, step: i64) -> Ref;
    NotAsMany = lists::not_as_many(found: i64, wanted: i64, or_more: i64);
    WrongCount = lists::wrong_count(lines: Text, count: i64, before: i64);

    KeepInt = barriers::keep_int(value: i64);
    KeepFloat = barriers::keep_float(value: f64);
    KeepObject = barriers::keep_object(value: Ref);
    KeepOpen = barriers::keep_object(value: Ref);
    Begins = ends::begins(object: Ref);
    Completes = ends::completes(object: Ref);
    WasComplete = ends::was_complete() -> bool;
    WeakObject = ends::weak_object(address: i64) -> Ref;
    WeakStage = ends::weak_stage() -> i64;
    LeaveBehind = ends::leave_behind(object: Ref);
    Collect = objects::collect();
    FindCircles = objects::found_circles();
    IsLast = ends::is_last(object: Ref);
    HideInt = barriers::hide_int(value: i64) -> i64;
    HideFloat = barriers::hide_float(value: f64) -> f64;

    ListSort = sorting::sort(list: List);
    ListSortBy = sorting::sort_by(list: List, by: List, largest_first: i64);

    InOrder = contents::in_order(a: Ref, b: Ref, order: i64) -> i64;
    Equal = contents::equal(a: Ref, b: Ref) -> i64;
    PrintObject = contents::print(object: Ref, after: u64);
    PrintLarge = contents::print_large(object: Ref, after: u64, failure: usize);

    AsideStarts = files::aside_starts(number: i64);
    AsideTaken = files::aside_taken(number: i64) -> Ref;
    AsideEnds = files::aside_ends(number: i64);
    ExampleStarts = context::example_starts();
    ExampleEnds = context::example_ends() -> Ref;

    ErrorLine = errors::line(error: Exception) -> Ref;
    ErrorNotes = errors::notes(error: Exception) -> Ref;
    ErrorPlaces = errors::places(error: Exception) -> usize;
    ErrorPlace = errors::place(error: Exception, index: usize) -> i64;
    ErrorPasses = errors::passes(error: Exception, place: i64);
    ErrorNear = errors::look_for_near(error: Exception, name: Text, names: Text);
    ErrorForgets = errors::forgets(error: Exception, left: usize);
    ErrorFollows = errors::follows(new: Exception, old: Exception);
    ErrorIsPart = errors::is_part(new: Exception, old: Exception) -> bool;
    HandledError = errors::handled_error() -> Ref;
    IsHandling = errors::is_handling() -> bool;
    ForgetNote = errors::forget_note();
    LastLine = context::set_last_line(line: Text);
    Entered = errors::entered();
    Left = errors::left() -> bool;
    Again = errors::again(error: Exception);
    Raised = errors::raised() -> i64;
    Catch = errors::catch() -> Ref;
    Handle = errors::handle(error: Exception);
    Handled = errors::handled(error: Exception);
    Hold = errors::hold(more: i64);
    Held = errors::held() -> i64;
    Complain = errors::complain(text: Text);
    NewError = errors::new_error(kind: Kind, text: Text, args: Text) -> Ref;
    Clean = errors::clean(object: Ref);
    NameOf = errors::name_of(object: Ref) -> Ref;

    TimeOf = system::time_of(clock: i64) -> i64;
    TimeSleep = system::sleep(nanoseconds: i64) -> i64;
    TimeOffset = system::time_offset(seconds: i64) -> i64;
    TimeIsSummer = system::time_is_summer(seconds: i64) -> i64;
    TimeBack = system::time_back(seconds: i64, is_summer: i64) -> i64;
    TimeText = system::time_text(format: Text, seconds: i64, is_local: i64) -> Ref;
    OsHere = system::here() -> Ref;
    OsChange = system::change(path: Text, what: i64, mode: i64);
    OsMove = system::move_file(from: Text, to: Text, what: i64);
    OsNames = system::names(path: Text, kinds: i64) -> Ref;
    OsLink = system::link_target(path: Text) -> Ref;
    OsAccess = system::access_to(path: Text, mode: i64) -> bool;
    OsCopy = system::copy_file(from: Text, to: Text);
    OsTimes = system::set_times(path: Text, read: i64, changed: i64, follows: i64);
    OsStat = system::details(path: Text, follows: i64) -> Ref;
    OsStatOpen = system::details_of_open(file: i64) -> Ref;
    OsDetail = system::detail(path: Text, what: i64) -> i64;
    OsVariables = system::variables() -> Ref;
    OsTerminal = system::terminal(file: i64) -> i64;
    OsProcess = system::process() -> i64;
    OsProcessors = system::processors() -> i64;
    OsRandom = system::random() -> i64;
    IntDigits = system::digits(most: i64) -> i64;

    LastFailure = calls::last_failure() -> i64;
    BusyNumber = calls::busy_number() -> i64;
    SystemCall = calls::call(what: i64, a: i64, b: i64) -> i64;
    SystemSeek = calls::seek(file: i64, offset: i64, whence: i64) -> i64;
    SystemOpen = calls::open(path: Text, flags: i64, mode: i64) -> i64;
    SystemRead = calls::read(file: i64, size: i64) -> Ref;
    SystemWrite = calls::write(file: i64, data: List, start: i64) -> i64;
    SystemText = calls::say(what: i64, number: i64) -> Ref;
    ProcessLeave = calls::leave(code: i64);
    SignalCatch = signals::catch(number: i64, action: i64) -> i64;
    SignalNext = signals::next() -> i64;

    MathAcos = math::acos(x: f64) -> f64;
    MathAcosh = math::acosh(x: f64) -> f64;
    MathAsin = math::asin(x: f64) -> f64;
    MathAsinh = math::asinh(x: f64) -> f64;
    MathAtan = math::atan(x: f64) -> f64;
    MathAtanh = math::atanh(x: f64) -> f64;
    MathCbrt = math::cube_root(x: f64) -> f64;
    MathCos = math::cos(x: f64) -> f64;
    MathCosWithSin = math::cos_with_sin(x: f64) -> f64;
    MathCosh = math::cosh(x: f64) -> f64;
    MathErf = math::erf(x: f64) -> f64;
    MathErfc = math::erfc(x: f64) -> f64;
    MathExp = math::exp(x: f64) -> f64;
    MathExp2 = math::exp2(x: f64) -> f64;
    MathExpm1 = math::expm1(x: f64) -> f64;
    MathGamma = math::gamma(x: f64) -> f64;
    MathLog = math::log(x: f64) -> f64;
    MathLog10 = math::log10(x: f64) -> f64;
    MathLog1p = math::log1p(x: f64) -> f64;
    MathLog2 = math::log2(x: f64) -> f64;
    MathLogGamma = math::log_gamma(x: f64) -> f64;
    MathMantissa = math::mantissa(x: f64) -> f64;
    MathSin = math::sin(x: f64) -> f64;
    MathSinWithCos = math::sin_with_cos(x: f64) -> f64;
    MathSinh = math::sinh(x: f64) -> f64;
    MathTan = math::tan(x: f64) -> f64;
    MathTanh = math::tanh(x: f64) -> f64;
    MathAtanOf = math::atan2(y: f64, x: f64) -> f64;
    MathCopySign = math::copy_sign(size: f64, sign: f64) -> f64;
    MathFmod = math::fmod(x: f64, y: f64) -> f64;
    MathHypot = math::hypot(x: f64, y: f64) -> f64;
    MathPower = math::pow(x: f64, y: f64) -> f64;
    MathRemainder = math::remainder(x: f64, y: f64) -> f64;
    MathFma = math::fma(x: f64, y: f64, z: f64) -> f64;
    MathMulAdd = math::mul_add(a: f64, b: f64, c: f64) -> f64;
    MathExponent = math::exponent(x: f64) -> i64;
    MathScale = math::scale(x: f64, power: i64) -> f64;
    MathNext = math::next(x: f64, y: f64, steps: i64) -> f64;
    MathDomain = math::domain(value: f64, wanted: Text);

    SystemPoll = processes::wait_for(files: Text, milliseconds: i64) -> Ref;
    ProcessStart = processes::start(paths: Text, arguments: Text, folder: Text, environment: Text, numbers: Text) -> i64;

    #[cfg(windows)] {
        OsWhole = system::whole(path: Text, what: i64) -> Ref;
    }

    #[cfg(unix)] {
        TimeZone = system::set_zone(zone: Text);
        LocaleText = languages::text_of(what: i64, number: i64, name: Text) -> Ref;
        LocaleNumber = languages::number_of(place: i64, one: Text, other: Text) -> i64;
        OsOwner = system::set_owner(path: Text, user: i64, group: i64, follows: i64);
        ProcessReplace = direct::replace(paths: Text, arguments: Text, environment: Text) -> i64;
        SystemAct = direct::act(what: i64, text: Text, data: List, a: i64, b: i64, c: i64, d: i64) -> i64;
        SystemAsk = direct::ask(what: i64, text: Text, a: i64, b: i64, c: i64) -> Ref;
        SharedStarts = shared::starts(size: i64, allow: i64, flags: i64, file: i64, offset: i64) -> i64;
        SharedEnds = shared::ends(number: i64);
        SharedPart = shared::part(number: i64, from: i64, to: i64) -> Ref;
        SharedByte = shared::byte(number: i64, at: i64) -> i64;
        SharedPut = shared::put(number: i64, at: i64, data: List);
        SharedPutByte = shared::put_byte(number: i64, at: i64, byte: i64);
        SharedShift = shared::shift(number: i64, to: i64, from: i64, end: i64);
        SharedFind = shared::find(number: i64, part: List, from: i64, to: i64, is_last: i64) -> i64;
        SharedSave = shared::save(number: i64, from: i64, to: i64, how: i64) -> i64;
        SharedAdvise = shared::advise(number: i64, from: i64, to: i64, what: i64) -> i64;
        SystemLog = records::log(what: i64, first: i64, second: i64, text: Text) -> i64;
        SystemSelect = events::choose(files: Text, microseconds: i64) -> Ref;
        SystemQueue = events::use_queue(what: i64, queue: i64, first: i64, second: i64, third: i64) -> Ref;
        SystemRecord = records::record(what: i64, first: i64, second: i64, data: List) -> Ref;
        SystemControl = records::control(is_device: i64, file: i64, what: i64, argument: i64) -> i64;
        SystemUser = records::someone(what: i64, name: Text, number: i64) -> Ref;
        SocketCall = sockets::call(what: i64, first: i64, second: i64, third: i64) -> i64;
        SocketAddress = sockets::address(what: i64, file: i64, data: List) -> Ref;
        SocketOption = sockets::option(file: i64, level: i64, option: i64, data: List, size: i64) -> Ref;
        SocketSend = sockets::send(file: i64, data: List, start: i64, flags: i64, to: List) -> i64;
        SocketReceive = sockets::receive(file: i64, size: i64, flags: i64, address: i64) -> Ref;
        SocketLookup = sockets::look_up(what: i64, host: Text, service: Text, numbers: Text) -> Ref;
    }
}

compiled! {
    /// An object whose attributes compiled code writes itself.
    ///
    /// # Safety
    /// No attribute may be read before it is written.
    #[unsafe(export_name = "typhon_New")]
    unsafe extern fn new_object(cx: &mut Context, shape: usize) -> Ref {
        objects::find_circles_if_many(cx);
        // SAFETY: the caller promises this.
        unsafe { objects::make(cx, shape) }
    }

    /// A list whose items compiled code writes itself.
    ///
    /// # Safety
    /// No item may be read before it is written.
    #[unsafe(export_name = "typhon_ListNew")]
    unsafe extern fn new_list(cx: &mut Context, shape: usize, length: i64) -> Ref {
        // The end of an object could change what the items come from.
        if objects::could_have_circles(cx) && cx.ends.is_none() {
            objects::find_circles(cx);
        }
        // SAFETY: the caller promises this.
        unsafe { lists::new(cx, shape, length) }
    }

    /// Prints text that is a part of the program.
    ///
    /// # Safety
    /// `text` must point at `size` bytes.
    #[unsafe(export_name = "typhon_PrintText")]
    unsafe extern fn print_text(cx: &mut Context, text: *const u8, size: usize) {
        // SAFETY: the caller promises this.
        cx.print_bytes(unsafe { core::slice::from_raw_parts(text, size) });
    }

    /// A number from the source that is too large for an instruction.
    ///
    /// # Safety
    /// `text` must point at `size` bytes.
    #[unsafe(export_name = "typhon_WordParse")]
    unsafe extern fn parse(cx: &mut Context, text: *const u8, size: usize) -> Word {
        // SAFETY: the caller promises this.
        word::parse(cx, unsafe { core::slice::from_raw_parts(text, size) })
    }
}
