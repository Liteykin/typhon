//! Paths and buffers. A function of the library whose parameter is a `StrPath` gets a text, and
//! whoever calls it can give anything that has the method `__fspath__`, which is called right
//! there. In the same way, one that wants `bytes` takes anything with a `__buffer__`.

use crate::walk::Checker;
use crate::{Kind, Ty};
use typhon_base::Source;
use typhon_syntax::{ExprId, Param, Sym};

impl Checker<'_, '_> {
    /// The methods that give the texts of all paths that an argument can be, if a parameter wants
    /// a text for them.
    pub(crate) fn path_methods(&self, param: &Param, found: Ty, wanted: Ty) -> Option<Vec<(u16, u32)>> {
        let known = &self.out.known;
        if known.sure(wanted) != Ty::Str
            || known.sure(found) != found
            || known.fits(found, wanted)
            || !Source::is_library(self.source.file_of(param.name.at))
            || !param.ty.is_some_and(|ty| self.source.snippet(self.tree.span(ty)).starts_with("StrPath"))
        {
            return None;
        }
        let all = known.alternatives(found);
        all.iter().filter(|&&ty| ty != Ty::Str).map(|&ty| known.special(ty, Sym::FSPATH)).collect()
    }

    /// Goes on if an argument is a path for a parameter that wants a text. Returns whether it is.
    pub(crate) fn path_argument(&mut self, param: &Param, value: ExprId, found: Ty, wanted: Ty) -> bool {
        let Some(methods) = self.path_methods(param, found, wanted) else { return false };
        for (class, function) in methods {
            self.note_calls(value, class, Sym::FSPATH, function);
        }
        self.out.as_texts.insert(value);
        true
    }

    /// The methods that give views of all buffers that an argument can be, if a parameter wants the
    /// bytes in them.
    pub(crate) fn buffer_methods(&self, param: &Param, found: Ty, wanted: Ty) -> Option<Vec<(u16, u32)>> {
        let known = &self.out.known;
        let has_bytes = |ty: &Ty| known.kind(*ty) == Some(Kind::Bytes);
        if known.sure(found) != found
            || known.fits(found, wanted)
            || !known.alternatives(wanted).iter().any(has_bytes)
            || !Source::is_library(self.source.file_of(param.name.at))
        {
            return None;
        }
        let all = known.alternatives(found);
        all.iter().filter(|&&ty| !known.fits(ty, wanted)).map(|&ty| known.special(ty, Sym::BUFFER)).collect()
    }

    /// Goes on if an argument becomes bytes for a parameter. Returns whether it does.
    pub(crate) fn buffer_argument(&mut self, param: &Param, value: ExprId, found: Ty, wanted: Ty) -> bool {
        let is_plain = matches!(found, Ty::Unknown | Ty::Str | Ty::None) || found.is_number();
        let Some(methods) = self.buffer_methods(param, found, wanted).filter(|_| !is_plain) else { return false };
        for (class, function) in methods {
            self.note_calls(value, class, Sym::BUFFER, function);
        }
        let in_one_piece =
            self.library_function("_bytes_in_one_piece", Source::VALUES).expect("it is there for every view");
        self.note_use(value, in_one_piece);
        self.out.as_bytes.insert(value, (wanted, in_one_piece));
        true
    }
}
