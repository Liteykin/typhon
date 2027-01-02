//! The runtime functions that compiled code can call, and the ways a program can fail.

use crate::Type;

/// Declares every routine once: its types and its [`Kind`]. The backends and the runtime build
/// their tables from this.
macro_rules! routines {
    ($($(#[$doc:meta])* $name:ident($($param:ident),*) -> $returns:ident $kind:ident;)*) => {
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
        #[repr(u16)]
        pub enum Routine { $($(#[$doc])* $name),* }

        impl Routine {
            pub const ALL: &[Routine] = &[$(Routine::$name),*];

            pub fn named(name: &str) -> Option<Routine> {
                match name { $(stringify!($name) => Some(Routine::$name),)* _ => None }
            }

            pub fn params(self) -> &'static [Type] {
                match self { $(Routine::$name => &[$(Type::$param),*]),* }
            }

            pub fn returns(self) -> Type {
                match self { $(Routine::$name => Type::$returns),* }
            }

            /// Whether a call changes nothing and always works.
            pub fn pure(self) -> bool {
                match self { $(Routine::$name => matches!(Kind::$kind, Kind::Pure | Kind::Reads | Kind::Makes)),* }
            }

            /// Whether the result only depends on the arguments.
            pub fn only_computes(self) -> bool {
                match self { $(Routine::$name => matches!(Kind::$kind, Kind::Pure)),* }
            }

            /// Whether it looks into the objects that it gets, and does nothing else.
            pub fn only_reads(self) -> bool {
                match self { $(Routine::$name => matches!(Kind::$kind, Kind::Reads)),* }
            }

            /// Whether it returns the lowest number when the result doesn't fit. See `Kind::Grows`.
            pub fn grows(self) -> bool {
                match self { $(Routine::$name => matches!(Kind::$kind, Kind::Grows)),* }
            }

            pub fn fails(self) -> bool {
                match self { $(Routine::$name => matches!(Kind::$kind, Kind::Fails)),* }
            }
        }
    };
}

enum Kind {
    Pure,
    Reads,
    /// It makes an object, and nothing is lost if a call whose result isn't used is left out.
    Makes,
    Fails,
    /// It never fails, but it does more than give a result.
    Acts,
    /// It returns the lowest number if the result needs more than 64 bits, and also if it fails.
    /// The wide version of the function then finds out which of the two it was.
    Grows,
}

routines! {
    /// The second number holds up to 7 bytes to write after the value, and the number of these
    /// bytes in its highest byte.
    PrintInt(Int, Int) -> Nothing Acts;
    PrintFloat(Float, Int) -> Nothing Acts;
    PrintBool(Int, Int) -> Nothing Acts;
    /// Takes an address and a size.
    PrintText(Int, Int) -> Nothing Acts;
    Ratio(Int, Int) -> Float Pure;
    PowerInts(Int, Int) -> Int Grows;
    FloorDivide(Float, Float) -> Float Pure;
    Remainder(Float, Float) -> Float Pure;
    PowerFloats(Float, Float) -> Float Fails;
    /// The same where nothing can go wrong.
    PowerPlain(Float, Float) -> Float Pure;
    /// Rounds to a number of digits after the point.
    RoundTo(Float, Int) -> Float Fails;
    /// The same for a number of digits that isn't negative, so nothing can go wrong.
    RoundPlain(Float, Int) -> Float Pure;
    /// -1, 0 or 1, or 2 when the float isn't a number.
    CompareMixed(Int, Float) -> Int Pure;
    /// How many times `range(low, high, step)` runs, as an unsigned number.
    RangeLength(Int, Int, Int) -> Int Pure;

    // The same operations and more for ints of any size. They borrow the words they get, except
    // where a comment says that they take the word over.
    WordAdd(Word, Word) -> Word Acts;
    WordSub(Word, Word) -> Word Acts;
    WordMul(Word, Word) -> Word Acts;
    WordFloorDiv(Word, Word) -> Word Fails;
    WordMod(Word, Word) -> Word Fails;
    WordAnd(Word, Word) -> Word Acts;
    WordOr(Word, Word) -> Word Acts;
    WordXor(Word, Word) -> Word Acts;
    WordShl(Word, Word) -> Word Fails;
    WordShr(Word, Word) -> Word Fails;
    WordPower(Word, Word) -> Word Fails;
    WordAbsolute(Word) -> Word Acts;
    WordBitLength(Word) -> Int Acts;
    WordBitCount(Word) -> Int Acts;
    /// Below zero, zero or above zero, like the difference.
    WordCompare(Word, Word) -> Int Acts;
    WordCompareFloat(Word, Float) -> Int Acts;
    WordToFloat(Word) -> Float Fails;
    WordRatio(Word, Word) -> Float Fails;
    WordTruncate(Float) -> Word Fails;
    WordRangeLength(Word, Word, Word) -> Word Acts;
    WordPrint(Word, Int) -> Nothing Fails;
    /// Takes the address and the size of a number that is written out in the code.
    WordParse(Int, Int) -> Word Acts;
    /// A number of up to 127 bits, from its high and its low half.
    WordPair(Int, Int) -> Word Acts;
    WordNew(Int) -> Word Acts;
    /// Takes over the word, which has to fit in 64 bits.
    WordInto(Word) -> Int Acts;
    /// Adds an owner.
    WordKeep(Word) -> Nothing Acts;
    /// Removes an owner.
    WordDrop(Word) -> Nothing Acts;
    /// The result of a function as a word, from the number that the function returned.
    WordAnswer(Int) -> Word Acts;
    /// The number that a function returns for a result. Takes over the word.
    WordGive(Word) -> Int Acts;
    /// The value of a module variable, from its number and what is stored there.
    WordLoad(Int, Int) -> Word Acts;
    /// What to store in the module variable with this number.
    WordStore(Int, Word) -> Int Acts;
    /// The value of an int in an object, from the object and what is stored there.
    WordGet(Object, Int) -> Word Acts;
    /// What to store for an int in an object.
    WordSet(Object, Word) -> Int Acts;
    /// The same as `WordAnswer` and `WordGive` for a further part of a result, by its number.
    WordExtra(Int, Int) -> Word Acts;
    WordMore(Int, Word) -> Int Acts;
    /// The number itself, for a place that only has 64 bits. If it doesn't fit, the program stops
    /// with the failure whose number is the second argument.
    WordFit(Word, Int) -> Int Fails;
    /// The same number, or the closest one that fits in 64 bits.
    WordClamp(Word) -> Int Reads;

    // Objects and lists. The routines borrow the objects they get, and the caller owns the results.
    /// A new object of a shape. Its attributes aren't set yet.
    New(Int) -> Object Acts;
    /// The same with zeros and `None` everywhere.
    NewEmpty(Int) -> Object Acts;
    /// The first free piece of memory for an object of this shape. It isn't an object yet, and the
    /// caller has to take it out of the list.
    Ready(Int) -> Object Acts;
    /// The JSON for the only item of a list. The number has the options, and the texts are the
    /// space for each level, what comes between two items, what comes after a key, and the classes.
    JsonWrite(Object, Int, Text, Text, Text, Text) -> Text Fails;
    /// The text of `pprint` for the only item of a list. The numbers are the indentation, the width
    /// of a line, how many levels to show, and the options. The text names the classes.
    PrettyWrite(Object, Int, Int, Int, Int, Text) -> Text Fails;
    ShortWrite(Object, Text, Text, Text) -> Text Fails;
    /// What was written before that failed.
    JsonRest() -> Text Acts;
    /// The same in steps, for a program that says what stands for an object. This takes the same
    /// options, and returns a number for the other routines.
    JsonStarts(Int, Text, Text, Text, Text) -> Int Acts;
    /// Writes the first item of a list, and adds the next object that waits to the list. Returns 0
    /// at the end, 1 if there is such an object, and 2 after a failure.
    JsonGoesOn(Int, Object) -> Int Acts;
    /// Moves what was written since the last time to a list of texts.
    JsonTake(Int, Object) -> Nothing Fails;
    JsonFails(Int) -> Nothing Fails;
    JsonEnds(Int) -> Nothing Acts;
    /// Adds what a text consists of, from an index on, to a list of numbers and one of texts.
    JsonParts(Text, Int, Int, Object, Object) -> Int Fails;
    /// Reads JSON into an empty list. The second text says which types are allowed.
    JsonRead(Text, Object, Text) -> Int Fails;
    /// A value in the format of `pickle`. The text says which types there are.
    PickleWrite(Object, Int, Int, Text) -> Object Fails;
    /// The same the other way round, into a list for one value.
    PickleRead(Object, Object, Int, Text) -> Text Fails;
    /// A number for what a `Pickler` or an `Unpickler` remembers, until nobody needs that any more.
    PickleStarts() -> Int Acts;
    PickleEnds(Int) -> Nothing Acts;
    // Files as memory, see `library/mmap.py`. The first one returns the number that the others take.
    SharedStarts(Int, Int, Int, Int, Int) -> Int Acts;
    SharedEnds(Int) -> Nothing Acts;
    SharedPart(Int, Int, Int) -> Object Acts;
    SharedByte(Int, Int) -> Int Acts;
    SharedPut(Int, Int, Object) -> Nothing Acts;
    SharedPutByte(Int, Int, Int) -> Nothing Acts;
    SharedShift(Int, Int, Int, Int) -> Nothing Acts;
    SharedFind(Int, Object, Int, Int, Int) -> Int Acts;
    SharedSave(Int, Int, Int, Int) -> Int Acts;
    SharedAdvise(Int, Int, Int, Int) -> Int Acts;
    // Bytes, see `library/bytes.py`. The second one returns text.
    BytesOf(Text, Int) -> Object Fails;
    BytesText(Object, Int, Int, Int) -> Text Fails;
    BytesTaken(Object) -> Object Fails;
    BytesFault(Object, Int) -> Int Reads;
    CodecNumber(Text) -> Int Fails;
    CodecEncode(Text, Int, Text) -> Object Fails;
    CodecDecode(Object, Int, Text) -> Text Fails;
    CodecUnfit(Text, Int) -> Text Fails;
    CodecWrong(Object, Int) -> Text Fails;
    BytesFind(Object, Object, Int, Int, Int) -> Int Reads;
    BytesViews(Object, Int) -> Int Acts;
    BytesOwners(Object) -> Int Acts;
    // Checksums, and bytes as letters, see `library/binascii.py`.
    Checksum(Int, Object, Int) -> Int Reads;
    LettersOf(Object, Object, Int) -> Object Fails;
    LettersHex(Object) -> Text Fails;
    LettersQuote(Object, Int) -> Object Fails;
    LettersUnquote(Object, Int) -> Object Fails;
    LettersOfAscii(Object, Object, Int) -> Object Fails;
    LettersPlaces(Object, Int) -> Object Fails;
    LettersRead(Int, Object, Int, Object, Object, Int) -> Int Acts;
    LettersReadHex(Object, Int, Object, Int) -> Int Acts;
    LettersWrap(Object, Int, Int, Int) -> Object Fails;
    // The hash functions, see `library/hashlib.py`.
    DigestStart(Int, Object, Object) -> Nothing Acts;
    DigestMd5(Int, Object, Object, Object) -> Nothing Acts;
    DigestSha1(Int, Object, Object, Object) -> Nothing Acts;
    DigestSha256(Int, Object, Object, Object) -> Nothing Acts;
    DigestSha512(Int, Object, Object, Object) -> Nothing Acts;
    DigestSha3(Int, Object, Object, Object) -> Nothing Acts;
    DigestBlake2b(Int, Object, Object, Object) -> Nothing Acts;
    DigestBlake2s(Int, Object, Object, Object) -> Nothing Acts;
    DigestRipemd160(Int, Object, Object, Object) -> Nothing Acts;
    DigestSm3(Int, Object, Object, Object) -> Nothing Acts;
    DigestMd5Sha1(Int, Object, Object, Object) -> Nothing Acts;
    DigestStretch(Int, Int, Object, Object, Int, Int) -> Object Fails;
    DigestFill(Object, Object, Int, Int, Int, Int) -> Object Fails;
    // The formats of `xz`, see `library/lzma.py`.
    BzipRuns(Object, Object, Object, Int, Int) -> Int Fails;
    BzipTurn(Object, Object) -> Int Fails;
    BzipFront(Object, Object, Object) -> Nothing Acts;
    BzipKinds(Object, Object, Object, Object) -> Nothing Acts;
    BzipWrite(Object, Object, Object, Object, Object) -> Nothing Fails;
    BzipTable(Object, Object, Int) -> Nothing Acts;
    BzipSymbols(Object, Object, Object, Object, Object, Object) -> Int Fails;
    BzipOutput(Object, Object, Object, Int) -> Nothing Fails;
    DeflateTable(Object, Int, Int, Object) -> Int Acts;
    DeflateSymbols(Object, Object, Object, Object, Object) -> Int Fails;
    DeflateLongest(Object, Object, Int, Int, Int, Int) -> Int Reads;
    DeflateUses(Object, Object) -> Nothing Acts;
    DeflateWrite(Object, Object, Object, Object) -> Nothing Fails;
    LzmaSize(Object, Int) -> Int Reads;
    LzmaWrite(Object, Object, Object, Int, Int) -> Object Fails;
    LzmaHead() -> Int Reads;
    LzmaRead(Object, Object, Object, Int, Int, Int) -> Int Acts;
    LzmaDelta(Object, Object, Int) -> Object Fails;
    // The format of `zstd`, see `library/compression/zstd.py`.
    ZstdSize(Object) -> Int Reads;
    ZstdStart(Object, Object) -> Int Acts;
    ZstdRead(Object, Object, Int, Int, Int, Int) -> Int Acts;
    ZstdSum(Object, Object) -> Int Acts;
    ZstdLearn(Object, Object, Object, Object) -> Nothing Acts;
    ZstdWrite(Object, Object, Object, Int) -> Object Fails;
    ZstdPackedSum(Object) -> Int Reads;
    // Numbers as bytes, see `library/struct.py`.
    StructRead(Object, Int, Int, Int, Int) -> Int Reads;
    StructReadFloat(Object, Int, Int, Int) -> Float Reads;
    StructWrite(Object, Int, Int, Int, Int) -> Nothing Acts;
    StructWriteFloat(Object, Int, Int, Int, Float) -> Int Acts;
    /// Regular expressions, see `library/re.py`.
    PatternRead(Text, Int, Object) -> Text Fails;
    PatternUnpack(Text, Object) -> Nothing Fails;
    PatternFind(Object, Text, Int, Int, Int, Object) -> Int Fails;
    PatternPart(Text, Int, Int) -> Text Fails;
    PatternPlace(Text, Int, Int) -> Int Reads;
    PatternTake(Text, Object, Int, Int, Object, Object, Text) -> Nothing Fails;
    /// A new object with the same parts, and one with copies of everything that is inside.
    ObjectCopy(Object) -> Object Fails;
    ObjectDeepCopy(Object) -> Object Fails;
    /// A tuple in the form of another type, given by its shape, or `None` if the tuple doesn't fit.
    /// The number is the purpose: 0 to test for the type, 1 to use the tuple as one, and 2 if no
    /// object can be `None`.
    TupleAs(Object, Int, Int) -> Object Fails;
    /// A new list of a shape and a length. Its items aren't set yet.
    ListNew(Int, Int) -> Object Fails;
    /// A new list of a shape and a length, with all items zero.
    ListZeros(Int, Int) -> Object Fails;
    ListGrow(Object) -> Nothing Fails;
    /// Makes a list one longer, with a gap where `insert` would put an item, and returns the place
    /// of the gap.
    ListOpen(Object, Int) -> Int Fails;
    /// Moves the item that `pop` would return to the end.
    ListLast(Object, Int) -> Nothing Fails;
    ListExtend(Object, Object) -> Nothing Fails;
    ListCopy(Object, Int) -> Object Fails;
    ListConcat(Object, Object) -> Object Fails;
    ListRepeat(Object, Int) -> Object Fails;
    /// The items from one place up to another one, which isn't included, with a step.
    ListSlice(Object, Int, Int, Int) -> Object Fails;
    /// `list[start:stop:step] = more`, or `del list[start:stop:step]` without `more`.
    ListReplace(Object, Object, Int, Int, Int) -> Nothing Fails;
    ListClear(Object) -> Nothing Acts;
    ListReverse(Object) -> Nothing Acts;
    // For code that `timeit` measures. These do nothing, but the optimizer can't know that: a value
    // that is kept counts as used, and one that is hidden could be any other value.
    KeepInt(Int) -> Nothing Acts;
    KeepFloat(Float) -> Nothing Acts;
    KeepObject(Object) -> Nothing Acts;
    HideInt(Int) -> Int Acts;
    HideFloat(Float) -> Float Acts;
    /// Does nothing either, but an object with a file stays open until here.
    KeepOpen(Object) -> Nothing Acts;
    // For objects of a class with a `__del__`. The first one is for a new object, and the second one
    // for when its `__init__` is done.
    Begins(Object) -> Nothing Acts;
    Completes(Object) -> Nothing Acts;
    /// Whether the `__init__` of the object that ends was done.
    WasComplete() -> Bool Acts;
    /// The object at an address that a weak reference has, and which of these references end now.
    WeakObject(Int) -> Object Acts;
    WeakStage() -> Int Acts;
    /// Leaves what a variable has to the exception that is on its way out of the function.
    LeaveBehind(Object) -> Nothing Acts;
    /// Hands over what a variable of a module has when the program ends.
    IsLast(Object) -> Nothing Acts;
    /// Frees all objects that only own each other.
    Collect() -> Nothing Acts;
    /// Does the same if there could be many of them. In a program with a `__del__`, `ListNew` leaves
    /// that to the compiler, because it can change what the items come from.
    FindCircles() -> Nothing Acts;
    /// Gives a new list another shape. A tuple of any length is a list that prints differently.
    ListBecome(Object, Int) -> Nothing Acts;
    /// Moves the items of a list into a new one for as long as it is being sorted.
    ListHide(Object) -> Object Acts;
    /// Moves them back, and returns whether nothing else changed the list in between.
    ListShow(Object, Object) -> Bool Acts;
    /// Sorts numbers. Equal ones can't be told apart, so the order among them doesn't matter.
    ListSort(Object) -> Nothing Fails;
    /// Sorts a list by the items of another one, which may be the same list. The last number says
    /// whether the largest come first.
    ListSortBy(Object, Object, Int) -> Nothing Fails;
    // The place of the first equal item between two places, plus one, or 0.
    ListHasInt(Object, Int, Int, Int) -> Int Acts;
    ListHasWord(Object, Word, Int, Int) -> Int Acts;
    ListHasFloat(Object, Float, Int, Int) -> Int Fails;
    ListHasObject(Object, Object, Int, Int) -> Int Fails;
    /// Adds floats with compensation for rounding errors, as CPython does.
    ListSum(Object, Float) -> Float Acts;
    /// The result from a sum and its compensation.
    SumEnd(Float, Float) -> Float Pure;
    /// Whether two objects have equal contents.
    Equal(Object, Object) -> Int Fails;
    /// Whether two objects are in an order. The number stands for a member of `Order`.
    InOrder(Object, Object, Int) -> Int Fails;
    /// Reports that a list has another length than the number of names it is assigned to.
    NotAsMany(Int, Int, Int) -> Nothing Fails;
    /// Reports that a call has another number of arguments than there are parameters. The text has
    /// a line for each number that is too small, and one for all that are too large.
    WrongCount(Text, Int, Int) -> Nothing Fails;
    PrintObject(Object, Int) -> Nothing Acts;
    /// The same for an object that can contain large numbers. The last argument is the [`Failure`]
    /// for a number with too many digits.
    PrintLarge(Object, Int, Int) -> Nothing Fails;

    // Dictionaries and sets. Both are lists of entries with a table that finds a key. A key is an
    // int, another number by its bits, a text, or an object.
    /// A new one of a shape, with room for a number of keys.
    MapNew(Int, Int) -> Object Fails;
    // The place of the entry with a key, or -1.
    MapFindInt(Object, Int) -> Int Reads;
    MapFindRaw(Object, Int) -> Int Fails;
    MapFindText(Object, Text) -> Int Reads;
    /// For a tuple of up to three ints. Missing ones are 0.
    MapFindParts(Object, Int, Int, Int) -> Int Reads;
    MapFindObject(Object, Object) -> Int Fails;
    /// For a key of another type than the keys of the dictionary or set, which can still be equal.
    MapFindOther(Object, Object) -> Int Fails;
    MapFindWord(Object, Word) -> Int Reads;
    MapFindWords(Object, Word, Word, Word) -> Int Reads;
    // The same, but a key that isn't there is added, with zero as its value.
    MapPlaceInt(Object, Int) -> Int Fails;
    MapPlaceRaw(Object, Int) -> Int Fails;
    MapPlaceText(Object, Text) -> Int Fails;
    MapPlaceParts(Object, Int, Int, Int) -> Int Fails;
    MapPlaceObject(Object, Object) -> Int Fails;
    MapPlaceWord(Object, Word) -> Int Fails;
    MapPlaceWords(Object, Word, Word, Word) -> Int Fails;
    // Removes an entry and returns where its old contents still are. They have no owner anymore.
    MapTakeInt(Object, Int) -> Int Fails;
    MapTakeRaw(Object, Int) -> Int Fails;
    MapTakeText(Object, Text) -> Int Fails;
    MapTakeParts(Object, Int, Int, Int) -> Int Fails;
    MapTakeObject(Object, Object) -> Int Fails;
    MapTakeOther(Object, Object) -> Int Fails;
    MapTakeWord(Object, Word) -> Int Fails;
    MapTakeWords(Object, Word, Word, Word) -> Int Fails;
    /// The same for the last entry of a dictionary, or for any entry of a set.
    MapTakeAny(Object) -> Int Fails;
    NamesFit(Object, Text, Int) -> Nothing Fails;
    /// The hash that Python has for a number.
    HashInt(Int) -> Int Pure;
    HashWord(Word) -> Int Reads;
    /// The hash for the result of a `__hash__` method.
    HashGiven(Int) -> Int Pure;
    HashGivenWord(Word) -> Int Reads;
    HashFloat(Float) -> Int Fails;
    /// The hash of a text or of any other object.
    HashObject(Object) -> Int Fails;
    /// The address of an object, for `id`.
    PlaceOf(Object) -> Int Pure;
    /// Whether two functions are the same one, which no method of an object is that was read twice.
    SameFunction(Object, Object) -> Int Reads;
    /// The hash of a tuple: the hashes of its parts are added one by one to the start value, and
    /// the last step takes the number of parts.
    HashPart(Int, Int) -> Int Pure;
    HashEnd(Int, Int) -> Int Pure;
    /// How many binary digits a number has, without its sign.
    IntBits(Int) -> Int Pure;
    WordBits(Word) -> Int Reads;
    /// The bits of a float that is a key.
    FloatBits(Float) -> Int Fails;
    /// Puts the entries into the order of iteration, without gaps.
    MapTidy(Object) -> Nothing Fails;
    /// Makes room for a number of further keys.
    MapReserve(Object, Int) -> Nothing Fails;
    MapClear(Object) -> Nothing Acts;
    MapCopy(Object) -> Object Fails;
    /// Adds all entries of the second one to the first one.
    MapMerge(Object, Object) -> Nothing Fails;
    /// A new set with what is in both (0), only in the first set (1), or in exactly one of them
    /// (2).
    SetCombine(Object, Object, Int) -> Object Fails;
    /// The same, but it changes the first set.
    SetReduce(Object, Object, Int) -> Nothing Fails;
    /// Whether the first set is a subset (0) or a proper subset (1) of the second one, or whether
    /// they have nothing in common (2).
    SetCompare(Object, Object, Int) -> Int Fails;
    /// Reports that a key isn't there. The text is what `repr` gives for the key.
    NoKey(Text) -> Nothing Fails;

    // Texts. Lengths and places count characters, not bytes.
    /// Prints a text without quotes.
    PrintString(Text, Int) -> Nothing Acts;
    /// The text of the character with this code point.
    Letter(Int) -> Text Makes;
    /// The code point of the character at a place, which has to exist.
    TextCode(Text, Int) -> Int Reads;
    /// Joins two texts. Takes over the first one.
    TextAdd(Text, Text) -> Text Fails;
    /// The same for the character with this code point.
    TextPush(Text, Int) -> Text Fails;
    TextRepeat(Text, Int) -> Text Fails;
    TextSlice(Text, Int, Int, Int) -> Text Fails;
    TextEqual(Text, Text) -> Int Reads;
    /// Below zero, zero or above zero, like the difference.
    TextCompare(Text, Text) -> Int Reads;
    /// Whether the second text is a part of the first one.
    TextHas(Text, Text) -> Int Reads;
    /// Fails with the message of an `assert`.
    NotTrue(Text) -> Nothing Fails;
    /// Whatever is printed until `TextEnd` becomes a text.
    TextStart() -> Nothing Acts;
    TextEnd() -> Text Fails;
    // The place of the first or the last equal part between two places, or -1.
    TextFind(Text, Text, Int, Int) -> Int Reads;
    TextFindLast(Text, Text, Int, Int) -> Int Reads;
    TextCount(Text, Text, Int, Int) -> Int Reads;
    TextStarts(Text, Text, Int, Int) -> Int Reads;
    TextEnds(Text, Text, Int, Int) -> Int Reads;
    /// Removes spaces, or the characters of the second text if there is one: 1 at the start, 2 at
    /// the end, 3 on both sides.
    TextStrip(Text, Text, Int) -> Text Fails;
    /// The first text without the second one at its start or its end, if it is there.
    TextWithoutStart(Text, Text) -> Text Fails;
    TextWithoutEnd(Text, Text) -> Text Fails;
    /// Returns a list of the shape in the last argument. The number before it is the maximum of
    /// splits, or below zero for no limit.
    TextSplit(Text, Text, Int, Int) -> Object Fails;
    TextSplitLast(Text, Text, Int, Int) -> Object Fails;
    TextLines(Text, Int, Int) -> Object Fails;
    /// The arguments of an exception, from its text and what `repr` writes for them.
    ErrorArguments(Text, Text, Int) -> Object Fails;
    /// The part before the separator. The separator and the rest are the further parts of the
    /// result. The number says whether to look for the last separator.
    TextPartition(Text, Text, Int) -> Text Fails;
    TextJoin(Text, Object) -> Text Fails;
    TextReplace(Text, Text, Text, Int) -> Text Fails;
    TextUpper(Text) -> Text Fails;
    /// What the module `unicodedata` knows about a letter. The second number is a table.
    LetterProperty(Int, Int) -> Int Pure;
    /// Its numeric value, or one that isn't a number. The second number is 1 for an old version of
    /// Unicode, and the third one says which kinds of numbers count.
    LetterNumber(Int, Int, Int) -> Float Pure;
    LetterBlock(Int) -> Text Makes;
    LetterParts(Int) -> Text Makes;
    LetterName(Int) -> Text Makes;
    LetterCalled(Text) -> Text Makes;
    LettersNormal(Text, Int) -> Text Makes;
    /// Where each part of a text ends that a person sees as one letter.
    LettersTogether(Text) -> Text Makes;
    TextLower(Text) -> Text Fails;
    /// For comparisons that ignore the case.
    TextFold(Text) -> Text Fails;
    TextSwap(Text) -> Text Fails;
    TextTitle(Text) -> Text Fails;
    TextCapitalize(Text) -> Text Fails;
    /// Pads to a width with a character: 1 at the start, 2 at the end, 3 on both sides.
    TextPad(Text, Int, Text, Int) -> Text Fails;
    TextZeros(Text, Int) -> Text Fails;
    TextTabs(Text, Int) -> Text Fails;
    // Each test only brings the tables into a program that it needs.
    TextIsAlnum(Text) -> Int Reads;
    TextIsAlpha(Text) -> Int Reads;
    TextIsAscii(Text) -> Int Reads;
    TextIsDecimal(Text) -> Int Reads;
    TextIsDigit(Text) -> Int Reads;
    TextIsIdentifier(Text) -> Int Reads;
    TextIsLower(Text) -> Int Reads;
    TextIsNumeric(Text) -> Int Reads;
    TextIsPrintable(Text) -> Int Reads;
    TextIsSpace(Text) -> Int Reads;
    TextIsTitle(Text) -> Int Reads;
    TextIsUpper(Text) -> Int Reads;
    /// Takes a text and a base, and 1 if the message about a wrong text isn't needed.
    TextToInt(Text, Int, Int) -> Int Grows;
    WordOfText(Text, Int) -> Word Fails;
    /// The number says the same as the last one of `TextToInt`.
    TextToFloat(Text, Int) -> Float Fails;
    /// Writes a text, if there is one, and reads a line.
    TextInput(Text) -> Text Fails;
    // Writes a value in a format. The numbers are the packed `Format`, the width and the precision.
    FormatInt(Int, Int, Int, Int) -> Nothing Fails;
    FormatWord(Word, Int, Int, Int) -> Nothing Fails;
    FormatFloat(Float, Int, Int, Int) -> Nothing Fails;
    FormatText(Text, Int, Int, Int) -> Nothing Fails;
    /// Writes a text as in a list, with quotes. The number is one of those in [`crate::format`].
    PrintQuoted(Text, Int) -> Nothing Acts;
    /// Reports that a text doesn't have the length of a single character.
    NotOneLetter(Int) -> Nothing Fails;

    // Files, by the object that a program has for one. The methods in the library with the same
    // names describe them.
    FileOpen(Object, Text, Text) -> Int Fails;
    FileAdopt(Object, Int) -> Int Acts;
    /// The same for a program that knows a descriptor. The last one says whether to close that.
    FileLends(Object) -> Nothing Acts;
    FileOpenWith(Object, Text, Text, Int, Text, Text, Text) -> Int Fails;
    FileRead(Object, Int) -> Text Fails;
    FileLine(Object, Int) -> Text Fails;
    FileWrite(Object, Text) -> Nothing Fails;
    // The same for a file with bytes. `FileAsBytes` marks a file as one.
    FileAsBytes(Object) -> Nothing Fails;
    FileReadBytes(Object, Int) -> Object Fails;
    FileLineBytes(Object, Int) -> Object Fails;
    FilePeek(Object) -> Object Fails;
    FileWriteBytes(Object, Object) -> Nothing Fails;
    FileFlush(Object) -> Nothing Fails;
    FileClose(Object) -> Nothing Fails;
    FileSeek(Object, Int, Int) -> Int Fails;
    FileTell(Object) -> Int Fails;
    /// The encoding, what to do with mistakes, what ends a line, and 1 if each one is written right
    /// away.
    FileChange(Object, Text, Text, Text, Int) -> Nothing Fails;
    /// Cuts a file off at a size, or at the current position.
    FileCut(Object, Int) -> Int Fails;
    /// Notes the path of a file that is only there for a while, and whether `close` deletes it.
    FileDelete(Object, Text, Int) -> Nothing Fails;
    /// Deletes such a file.
    FileEnd(Object) -> Nothing Fails;
    /// The descriptor of the file.
    FileNumber(Object) -> Int Fails;
    FileIsTerminal(Object) -> Bool Fails;
    /// Sets the limit for the digits of an int as a text, unless it is -1, and returns the last one.
    IntDigits(Int) -> Int Acts;
    // Output (1) or errors (2) that go to another place in the program, see `library/contextlib.py`.
    AsideStarts(Int) -> Nothing Acts;
    AsideTaken(Int) -> Text Fails;
    AsideEnds(Int) -> Nothing Acts;
    // The examples in docstrings, see `library/doctest.py`. After `ExampleStarts`, the output is
    // kept, and `ExampleEnds` returns it.
    ExampleStarts() -> Nothing Acts;
    ExampleEnds() -> Text Fails;
    /// The last line of a traceback for an exception, the notes that come after it, and the whole
    /// traceback.
    ErrorLine(Object) -> Text Fails;
    ErrorNotes(Object) -> Text Fails;
    ErrorTrace(Object) -> Text Fails;
    /// The number of places in the traceback of an exception.
    ErrorPlaces(Object) -> Int Acts;
    /// One of them. The innermost one is the first.
    ErrorPlace(Object, Int) -> Int Acts;
    /// Adds one, as if the exception came by there.
    ErrorPasses(Object, Int) -> Nothing Acts;
    /// Leaves only so many of them, the first ones.
    ErrorNear(Object, Text, Text) -> Nothing Acts;
    ErrorForgets(Object, Int) -> Nothing Acts;
    /// These two are for the parts of an `ExceptionGroup`.
    ErrorFollows(Object, Object) -> Nothing Acts;
    ErrorIsPart(Object, Object) -> Bool Acts;
    /// The exception that is being handled, and whether there is one.
    HandledError() -> Object Fails;
    IsHandling() -> Bool Fails;

    // The module `math`. Its functions in the library check the domains.
    MathAcos(Float) -> Float Pure;
    MathAcosh(Float) -> Float Pure;
    MathAsin(Float) -> Float Pure;
    MathAsinh(Float) -> Float Pure;
    MathAtan(Float) -> Float Pure;
    MathAtanh(Float) -> Float Pure;
    MathCbrt(Float) -> Float Pure;
    MathCos(Float) -> Float Pure;
    /// These two are for code that needs both.
    MathCosWithSin(Float) -> Float Pure;
    MathSinWithCos(Float) -> Float Pure;
    MathCosh(Float) -> Float Pure;
    MathErf(Float) -> Float Pure;
    MathErfc(Float) -> Float Pure;
    MathExp(Float) -> Float Pure;
    MathExp2(Float) -> Float Pure;
    MathExpm1(Float) -> Float Pure;
    MathGamma(Float) -> Float Pure;
    MathLog(Float) -> Float Pure;
    MathLog10(Float) -> Float Pure;
    MathLog1p(Float) -> Float Pure;
    MathLog2(Float) -> Float Pure;
    MathLogGamma(Float) -> Float Pure;
    MathMantissa(Float) -> Float Pure;
    MathSin(Float) -> Float Pure;
    MathSinh(Float) -> Float Pure;
    MathTan(Float) -> Float Pure;
    MathTanh(Float) -> Float Pure;
    MathAtanOf(Float, Float) -> Float Pure;
    MathCopySign(Float, Float) -> Float Pure;
    MathFmod(Float, Float) -> Float Pure;
    /// The one of the C library, which rounds differently than `math.hypot`.
    MathHypot(Float, Float) -> Float Pure;
    MathPower(Float, Float) -> Float Pure;
    MathRemainder(Float, Float) -> Float Pure;
    MathFma(Float, Float, Float) -> Float Pure;
    /// `a * b + c`, rounded once or twice, like the same line of C in CPython.
    MathMulAdd(Float, Float, Float) -> Float Pure;
    /// A float is `m * 2**e`, where `MathMantissa` is `m`, from 0.5 up to 1, and `MathExponent` is
    /// `e`.
    MathExponent(Float) -> Int Pure;
    MathScale(Float, Int) -> Float Pure;
    /// The float that is a number of steps closer to the second one.
    MathNext(Float, Float, Int) -> Float Pure;
    /// Reports a number outside of a function's domain. The text says what the function expects.
    MathDomain(Float, Text) -> Nothing Fails;

    /// The number of arguments of the program, including its own name, and one of them.
    SysArguments() -> Int Acts;
    SysArgument(Int) -> Text Acts;
    SysPlatform() -> Text Makes;

    // The modules `os` and `time`. A result of several texts is one text with a zero between them.
    /// The nanoseconds of one of four clocks.
    TimeOf(Int) -> Int Acts;
    TimeSleep(Int) -> Int Acts;
    TimeOffset(Int) -> Int Acts;
    TimeIsSummer(Int) -> Int Acts;
    TimeBack(Int, Int) -> Int Acts;
    /// Sets the local time zone: `=` and its name, or nothing for the one of the system.
    TimeZone(Text) -> Nothing Acts;
    TimeText(Text, Int, Int) -> Text Acts;
    LocaleText(Int, Int, Text) -> Text Fails;
    LocaleNumber(Int, Text, Text) -> Int Acts;
    OsHere() -> Text Fails;
    /// The first number says what to do with the path.
    OsChange(Text, Int, Int) -> Nothing Fails;
    OsMove(Text, Text, Int) -> Nothing Fails;
    /// The names in a folder. If the number isn't 0, a letter for the type comes before each name.
    OsNames(Text, Int) -> Text Fails;
    OsLink(Text) -> Text Fails;
    /// A path that Windows makes from another one. The number says which one.
    OsWhole(Text, Int) -> Text Acts;
    OsAccess(Text, Int) -> Bool Fails;
    /// Copies the contents of a file.
    OsCopy(Text, Text) -> Nothing Fails;
    OsTimes(Text, Int, Int, Int) -> Nothing Fails;
    /// All numbers that the system has for a file. The number is 0 for a link itself.
    OsStat(Text, Int) -> Text Fails;
    /// The same for the number of an open file.
    OsStatOpen(Int) -> Text Fails;
    /// The user, the group, and 0 to set those of a link itself.
    OsOwner(Text, Int, Int, Int) -> Nothing Fails;
    /// One of the numbers that the system has for a file.
    OsDetail(Text, Int) -> Int Fails;
    OsVariables() -> Text Acts;
    OsProcess() -> Int Acts;
    /// The columns of the terminal behind an open file, plus 2**16 times its lines.
    OsTerminal(Int) -> Int Fails;
    OsProcessors() -> Int Acts;
    OsRandom() -> Int Acts;
    /// Calls of the system. They return less than 0 or something empty after a failure.
    LastFailure() -> Int Acts;
    BusyNumber() -> Int Acts;
    SystemCall(Int, Int, Int) -> Int Acts;
    SystemSeek(Int, Int, Int) -> Int Acts;
    SystemOpen(Text, Int, Int) -> Int Acts;
    SystemRead(Int, Int) -> Object Acts;
    SystemWrite(Int, Object, Int) -> Int Acts;
    /// Waits for files.
    SystemPoll(Text, Int) -> Text Acts;
    SystemSelect(Text, Int) -> Text Acts;
    SystemQueue(Int, Int, Int, Int, Int) -> Text Acts;
    SystemText(Int, Int) -> Text Acts;
    SignalCatch(Int, Int) -> Int Acts;
    SignalNext() -> Int Acts;
    SystemRecord(Int, Int, Int, Object) -> Object Acts;
    SystemControl(Int, Int, Int, Int) -> Int Acts;
    SystemUser(Int, Text, Int) -> Text Acts;
    SocketCall(Int, Int, Int, Int) -> Int Acts;
    SocketAddress(Int, Int, Object) -> Object Acts;
    SocketOption(Int, Int, Int, Object, Int) -> Object Acts;
    SocketSend(Int, Object, Int, Int, Object) -> Int Acts;
    SocketReceive(Int, Int, Int, Int) -> Object Acts;
    SocketLookup(Int, Text, Text, Text) -> Text Acts;
    /// Starts another program.
    ProcessStart(Text, Text, Text, Text, Text) -> Int Acts;
    /// Ends the program right here.
    ProcessLeave(Int) -> Nothing Acts;
    /// Turns the process into another program.
    ProcessReplace(Text, Text, Text) -> Int Acts;
    /// What `os` hands to the system almost as it is.
    SystemAct(Int, Text, Object, Int, Int, Int, Int) -> Int Acts;
    SystemAsk(Int, Text, Int, Int, Int) -> Object Acts;
    SystemLog(Int, Int, Int, Text) -> Int Acts;

    // Exceptions. An exception is pending from where it is raised to where it is caught.
    /// Raises the exception for the failure with this number, unless something else went wrong just
    /// before. The text replaces the usual message.
    Fail(Int, Text) -> Nothing Acts;
    /// Raises an exception, which remembers the one that is being handled.
    Throw(Object) -> Nothing Acts;
    /// Raises an exception again that is already on its way, without changing what it remembers.
    Again(Object) -> Nothing Acts;
    /// Notes that an exception passed through this place.
    Note() -> Nothing Acts;
    /// A traceback ends with this line if the program stops before the next call of this, unless
    /// the text is empty.
    LastLine(Text) -> Nothing Acts;
    /// The last noted place is a `yield` where the exception left the block of a `with`.
    Entered() -> Nothing Acts;
    /// Whether the exception came in like that. If so, that place and all after it are forgotten.
    Left() -> Bool Acts;
    /// The shape of the pending exception.
    Raised() -> Int Acts;
    /// The pending exception, which stops being pending.
    Catch() -> Object Acts;
    /// The same if nothing needs to know which exception it is.
    Forget() -> Nothing Acts;
    /// The same after a routine that was told so and only noted that it failed.
    ForgetNote() -> Nothing Acts;
    /// An exception is being handled from here on.
    Handle(Object) -> Nothing Acts;
    /// The exception isn't being handled any more.
    Handled(Object) -> Nothing Acts;
    /// Changes the number of objects that stop where they have to do something before they go away.
    Hold(Int) -> Nothing Acts;
    /// The number of them.
    Held() -> Int Acts;
    /// Writes a line to the standard error output.
    Complain(Text) -> Nothing Acts;
    /// A new exception of a shape, with the text that `str` gives and what `repr` writes between
    /// the parentheses. If the latter is `None`, `repr` writes the text in quotes.
    NewError(Int, Text, Text) -> Object Makes;
    /// Clears an object whose attributes aren't set yet, in case they never will be.
    Clean(Object) -> Nothing Acts;
    /// The name of the class of an object.
    NameOf(Object) -> Text Makes;
    /// Adds an owner.
    Keep(Object) -> Nothing Acts;
    /// Removes an owner. Without any owner, the object is freed, and so is what only it owned.
    Drop(Object) -> Nothing Acts;
    /// The same for an object whose header already says that the owner is gone.
    Dropped(Object) -> Nothing Acts;
}

/// The exceptions that a routine can raise.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Raises {
    /// It never fails, or only in ways that no program can catch.
    Nothing,
    /// Always the same exception.
    One(&'static str),
    /// One of these exceptions, or a subclass of one.
    Several(&'static [&'static str]),
    /// Whatever the code of the program raises that the routine calls.
    Anything,
}

impl Routine {
    /// Whether it looks for a key and returns its place or -1.
    pub fn finds_place(self) -> bool {
        use Routine::*;
        matches!(
            self,
            MapFindInt
                | MapFindRaw
                | MapFindText
                | MapFindParts
                | MapFindObject
                | MapFindOther
                | MapFindWord
                | MapFindWords
        )
    }

    /// Whether it returns the place of a key, which it adds if necessary.
    pub fn makes_place(self) -> bool {
        use Routine::*;
        matches!(
            self,
            MapPlaceInt | MapPlaceRaw | MapPlaceText | MapPlaceParts | MapPlaceObject | MapPlaceWord | MapPlaceWords
        )
    }

    /// Whether it starts with a search for objects that only own each other, if there could be many.
    /// Their end can run any code of the program, which is why no routine searches later: it could
    /// have looked at something that this code changes.
    pub const fn finds_circles(self) -> bool {
        use Routine::*;
        matches!(
            self,
            New | NewEmpty
                | Ready
                | NewError
                | ListCopy
                | ListConcat
                | ListRepeat
                | ListSlice
                | MapNew
                | MapCopy
                | SetCombine
                | ObjectCopy
                | ObjectDeepCopy
                | JsonRead
                | PickleRead
                | Collect
                | FindCircles
        )
    }

    /// Whether it can put ints of more than 64 bits into objects by itself.
    pub fn makes_large(self) -> bool {
        matches!(self, Routine::JsonRead | Routine::PickleRead)
    }

    /// What a program can catch when it calls this routine. For routines with ints, that includes
    /// what goes wrong with large ones.
    pub fn raises(self) -> Raises {
        use Routine::*;
        match self {
            ListReplace | NotAsMany | TextToInt | WordOfText | TextToFloat | MathDomain | PrintInt | WordPrint
            | FormatFloat | FormatText => Raises::One("ValueError"),
            JsonWrite => Raises::Several(&["TypeError", "ValueError"]),
            JsonFails => Raises::Several(&["TypeError", "ValueError", "RecursionError"]),
            ListLast => Raises::Several(&["IndexError", "OverflowError"]),
            NoKey | MapTakeAny => Raises::One("KeyError"),
            NotTrue => Raises::One("AssertionError"),
            NotOneLetter | WrongCount | NamesFit => Raises::One("TypeError"),
            // These take places and counts, which can be too large.
            ListNew | ListZeros | ListRepeat | TextPad | TextRepeat | TextZeros => {
                Raises::Several(&["MemoryError", "OverflowError"])
            }
            DigestStretch | DigestFill => Raises::One("MemoryError"),
            ListOpen | TextTabs | TextSplit | TextSplitLast | TextReplace => Raises::One("OverflowError"),
            WordToFloat | WordRatio | RoundTo => Raises::One("OverflowError"),
            PowerInts | WordPower | PowerFloats => Raises::Several(&["ZeroDivisionError", "OverflowError"]),
            FormatInt | FormatWord => Raises::Several(&["ValueError", "OverflowError"]),
            // Text that isn't UTF-8 is a `ValueError`.
            TextInput => Raises::Several(&["EOFError", "ValueError"]),
            FileReadBytes | FileLineBytes | FilePeek | FileWriteBytes => Raises::One("OSError"),
            FileOpen | FileOpenWith | FileChange | FileRead | FileLine | FileWrite | FileFlush | FileClose
            | FileSeek | FileTell | FileCut | FileEnd | FileNumber | FileIsTerminal | LocaleText | OsHere
            | OsTerminal | OsChange | OsMove | OsNames | OsDetail | OsLink | OsAccess | OsCopy | OsTimes | OsStat
            | OsOwner => Raises::Several(&["OSError", "ValueError"]),
            OsStatOpen => Raises::One("OSError"),
            _ => Raises::Nothing,
        }
    }

    pub fn can_raise(self, failure: Failure) -> bool {
        match self.raises() {
            Raises::Nothing => false,
            Raises::One(name) => failure.exception() == Some(name),
            Raises::Several(_) | Raises::Anything => failure.can_be_caught(),
        }
    }

    /// Whether it takes one more argument: the place in the code that it is called from.
    pub fn notes_place(self) -> bool {
        matches!(self, Routine::Fail | Routine::Throw | Routine::Note | Routine::Forget)
    }
}

impl Failure {
    /// Whether a program can go on after it. It can't if the stack or the memory is used up, or if
    /// Typhon can't do what Python would.
    pub const fn can_be_caught(self) -> bool {
        self.exception().is_some() && !matches!(self, Failure::Recursion | Failure::OutOfMemory)
    }

    /// Whether only programs that open files can fail like this.
    pub fn is_about_files(self) -> bool {
        (Failure::FileMissing as u8..=Failure::WrongMode as u8).contains(&(self as u8))
    }
}

macro_rules! failures {
    ($($(#[$doc:meta])* $name:ident = $exception:expr, $message:expr;)*) => {
        /// Why a program stopped.
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        #[repr(u8)]
        pub enum Failure { $($(#[$doc])* $name),* }

        impl Failure {
            pub const ALL: &[Failure] = &[$(Failure::$name),*];

            /// The exception that Python raises here, or `None` where only Typhon has to stop.
            pub const fn exception(self) -> Option<&'static str> {
                match self { $(Failure::$name => $exception),* }
            }

            pub fn message(self) -> &'static str {
                match self { $(Failure::$name => $message),* }
            }
        }
    };
}

failures! {
    DivideByZero = Some("ZeroDivisionError"), "division by zero";
    ZeroToNegativePower = Some("ZeroDivisionError"), "zero to a negative power";
    // The message of the system for the error `ERANGE`.
    PowerTooLarge = Some("OverflowError"), if cfg!(target_os = "linux") {
        "(34, 'Numerical result out of range')"
    } else {
        "(34, 'Result too large')"
    };
    NegativeShift = Some("ValueError"), "negative shift count";
    NanToInt = Some("ValueError"), "cannot convert float NaN to integer";
    InfinityToInt = Some("OverflowError"), "cannot convert float infinity to integer";
    ZeroStep = Some("ValueError"), "range() arg 3 must not be zero";
    Assertion = Some("AssertionError"), "";
    /// The stack is used up.
    Recursion = Some("RecursionError"), "maximum recursion depth exceeded";
    /// There are as many calls as Python allows. Only a program that handles this counts them.
    TooDeep = Some("RecursionError"), "maximum recursion depth exceeded";
    TooLargeForFloat = Some("OverflowError"), "int too large to convert to float";
    RatioTooLarge = Some("OverflowError"), "integer division result too large for a float";
    TooManyDigits = Some("ValueError"), "Exceeds the limit (4300 digits) for integer string conversion; \
        use sys.set_int_max_str_digits() to increase the limit";
    IndexOutOfRange = Some("IndexError"), "list index out of range";
    AssignOutOfRange = Some("IndexError"), "list assignment index out of range";
    PopFromEmpty = Some("IndexError"), "pop from empty list";
    ListChanged = Some("ValueError"), "list modified during sort";
    NotInList = Some("ValueError"), "list.index(x): x not in list";
    NothingToRemove = Some("ValueError"), "list.remove(x): x not in list";
    TextOutOfRange = Some("IndexError"), "string index out of range";
    PartNotFound = Some("ValueError"), "substring not found";
    EmptySeparator = Some("ValueError"), "empty separator";
    CharacterRange = Some("ValueError"), "chr() arg not in range(0x110000)";
    CharacterArgument = Some("OverflowError"), "%c arg not in range(0x110000)";
    CharacterTooLarge = Some("OverflowError"), "Python int too large to convert to C long";
    PrecisionTooLarge = Some("ValueError"), "precision too big";
    WrongBase = Some("ValueError"), "int() base must be >= 2 and <= 36, or 0";
    EndOfInput = Some("EOFError"), "EOF when reading a line";
    // Errors of the system about files. The message has the number of the error and the path.
    FileMissing = Some("FileNotFoundError"), "";
    FileIsThere = Some("FileExistsError"), "";
    FileForbidden = Some("PermissionError"), "";
    FileIsFolder = Some("IsADirectoryError"), "";
    FileNoFolder = Some("NotADirectoryError"), "";
    PipeBroken = Some("BrokenPipeError"), "";
    FileFailed = Some("OSError"), "";
    NotReadable = Some("UnsupportedOperation"), "not readable";
    NotWritable = Some("UnsupportedOperation"), "not writable";
    FileClosed = Some("ValueError"), "I/O operation on closed file.";
    WrongMode = Some("ValueError"), "";
    /// These include the text in their message.
    NotACharacter = Some("TypeError"), "ord() expected a character";
    NotANumber = Some("ValueError"), "invalid literal for int()";
    NotAFloat = Some("ValueError"), "could not convert string to float";
    RoundedTooLarge = Some("OverflowError"), "rounded value too large to represent";
    NotOneFill = Some("TypeError"), "The fill character must be exactly one character long";
    ZeroSliceStep = Some("ValueError"), "slice step cannot be zero";
    PopOutOfRange = Some("IndexError"), "pop index out of range";
    IndexTooLarge = Some("IndexError"), "cannot fit 'int' into an index-sized integer";
    CountTooLarge = Some("OverflowError"), "cannot fit 'int' into an index-sized integer";
    PlaceTooLarge = Some("OverflowError"), "Python int too large to convert to C ssize_t";
    IntTooLarge = Some("OverflowError"), "Python int too large to convert to C int";
    OutOfMemory = Some("MemoryError"), "";
    /// There isn't as much memory as somebody wants for a single object.
    TooMuchMemory = Some("MemoryError"), "";
    EmptyMinimum = Some("ValueError"), "min() iterable argument is empty";
    EmptyMaximum = Some("ValueError"), "max() iterable argument is empty";
    NoNext = Some("StopIteration"), "";
    NoYield = Some("RuntimeError"), "generator didn't yield";
    Running = Some("ValueError"), "generator already executing";
    EmptyDict = Some("KeyError"), "'popitem(): dictionary is empty'";
    EmptySet = Some("KeyError"), "'pop from an empty set'";
    DictResized = Some("RuntimeError"), "dictionary changed size during iteration";
    SetResized = Some("RuntimeError"), "Set changed size during iteration";
    /// The message is the key.
    KeyNotFound = Some("KeyError"), "";
    /// The message has the type of the key, and what its `__hash__` said.
    NotAKey = Some("TypeError"), "";
    NotAnElement = Some("TypeError"), "";
    /// These have numbers in their message.
    OutsideDomain = Some("ValueError"), "";
    SliceSize = Some("ValueError"), "attempt to assign sequence to extended slice of another size";
    TooManyParts = Some("ValueError"), "too many values to unpack";
    TooFewParts = Some("ValueError"), "not enough values to unpack";
    NegativeLength = Some("ValueError"), "__len__() should return >= 0";
    /// These get their message from the code.
    WrongValue = Some("ValueError"), "";
    WrongType = Some("TypeError"), "";
    BeyondRange = Some("OverflowError"), "";
    NoneAttribute = Some("AttributeError"), "";
    NoneItems = Some("TypeError"), "";
    /// An object lacks an attribute that others of its class have.
    NoAttribute = Some("AttributeError"), "";
    NoObjects = Some("TypeError"), "";
    OtherCount = Some("TypeError"), "";
    NoOperator = Some("TypeError"), "unsupported operand types";
    /// The dictionary of a `**` argument has a name that is also given on its own.
    GivenTwice = Some("TypeError"), "";
    WrongNames = Some("TypeError"), "";
    /// A function reads a variable of an enclosing function before it is set.
    NotSet = Some("NameError"), "";
    NotSetHere = Some("UnboundLocalError"), "";
    /// A pending exception object. `Passed` means that the exception already noted this place.
    Raised = Some("Exception"), "";
    Passed = Some("Exception"), "";
    /// This doesn't stop the program. The function goes on in its wide version.
    TooBig = None, "this whole number needs more than 64 bits";
    /// From here on, Python would go on where Typhon has to stop.
    TooLarge = None, "this whole number needs more than a gigabyte";
    ComplexResult = None, "in Python, this power is a complex number; `complex(x) ** y` is always one";
    FractionResult = None, "an int to a negative power is a float in Python; write the base as a float";
    AmountBelowZero = None, "a format needs a width and a precision that aren't below zero";
    TextTooLarge = None, "this text needs more than 4 gigabytes";
    NotUtf8 = Some("UnicodeDecodeError"), "";
    NoBytes = None, "the mode of a file with bytes has to be written out where it is opened";
    OtherEncoding = None, "this version only reads and writes UTF-8";
    WriteAfterRead = None, "writing in the middle of what was read needs a `seek` first";
    PlaceUnknown = None, "this version can't tell the place after `next`, or between lines that end with `\\r`";
    HalfCharacter = None, "this character is only half of one, which this version's text can't have";
    OtherOption = None, "a `**` gives something of another type to a parameter, or doesn't fit to each method";
    OtherArgument = None, "this version only gives the arguments of an exception if all of them are texts";
    NoneAgain = None, "this was tested before, but it is `None` again by now";
    NoneFound = None, "this is `None`, and the types that Typhon has found for this program don't allow it";
    NotOwnClass = None, "this method promises `Self`, and gives back an object of a base class";
    SecondYield = None, "a function with `@contextmanager` came to a second `yield`";
    OtherClass = None, "a test said that this has another type, but that isn't true, or something else took its place";
    OtherCast = None, "a `cast` names a type that this value doesn't have";
    OtherAny = None, "an `Any` is used as something that it isn't";
    OtherEqual = None, "an `__eq__` gets something that this version can't give it, or that it has no `isinstance` for";
    OtherLiteral = None, "a value isn't one of those that its `Literal` type names, and nothing here is for that";
    SameValue = None, "in Python, whether equal numbers, texts or tuples are the same object depends on how they were made";
    NanInList = None, "something here isn't equal to itself (like NaN), so Python's answer depends on which objects are the same";
    NanAsKey = None, "in Python, whether NaN is found as a key depends on which objects are the same";
    KeysReplaced = None, "a loop goes over this, and some keys were taken out and others added; \
        what Python does next depends on how it stores them";
    /// The library says what Python would do and Typhon doesn't.
    NotYet = None, "";
    EmptySum = None, "in Python, the sum of no floats is the int 0; `sum(..., 0.0)` is always a float";
    ShownAndChanged = None, "a method goes over this while it is being printed, and some keys were taken out before";
    /// An int of more than 64 bits was used where Python raises an exception for it.
    NotCaught = None, "Python raises an exception here because this number is too large, and this version can't catch it";
    NanInOrder = None, "in Python, the order of a list with NaN depends on how it is sorted";
}
