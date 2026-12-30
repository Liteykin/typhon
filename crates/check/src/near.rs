//! What a traceback suggests for an attribute that an object turns out to lack.

use crate::Ty;
use crate::walk::Checker;
use std::collections::HashMap;
use typhon_abi::near::closest;
use typhon_syntax::Sym;

/// Python looks for the name in this many attributes of the object.
const MOST: usize = 20;

/// A name that may have been meant instead.
pub struct Near {
    pub name: String,
    /// The number of its attribute, if the object can lack that one as well.
    pub index: Option<u32>,
}

/// For a class, the name of an attribute, and whether that is read from the `self` of a method, all
/// names that an object may have, up to the first that it certainly has.
pub type AllNear = HashMap<(u16, Sym, bool), Vec<Near>>;

impl Checker<'_, '_> {
    pub(crate) fn find_near(&mut self) {
        let mut all = AllNear::new();
        for class in 0..self.out.known.classes.len() as u16 {
            let known = &self.out.known;
            let fields = 0..known.classes[class as usize].fields.len() as u32;
            for index in fields.filter(|&index| known.can_miss(class, index)) {
                let name = known.classes[class as usize].fields[index as usize].name.sym;
                for is_self in [false, true] {
                    let near = self.near(class, name, is_self);
                    if !near.is_empty() {
                        all.insert((class, name, is_self), near);
                    }
                }
            }
        }
        self.out.near = all;
    }

    fn near(&self, class: u16, name: Sym, is_self: bool) -> Vec<Near> {
        let name = self.tree.symbols.name(name);
        let Some(mut names) = self.names_of_class(class, true) else { return vec![] };
        // Python only shows hidden names to those who asked for one, or are inside.
        names.retain(|other| is_self || name.starts_with('_') || !other.starts_with('_'));
        let mut all = vec![];
        while let Some(near) = closest(name, names.iter().map(|name| &**name)).map(String::from) {
            let index = self.lacking(class, &near);
            names.remove(&near);
            all.push(Near { name: near, index });
            if index.is_none() {
                return all;
            }
        }
        all.extend(self.near_inside(class, name));
        all
    }

    /// The number of an attribute that an object of this class can lack.
    fn lacking(&self, class: u16, name: &str) -> Option<u32> {
        let known = &self.out.known;
        let mut fields = known.classes[class as usize].fields.iter();
        let index = fields.position(|field| self.tree.full_name(field.name) == name)? as u32;
        known.can_lack(class, index).then_some(index)
    }

    /// An attribute whose value has the name.
    fn near_inside(&self, class: u16, name: &str) -> Option<Near> {
        let names = self.names_of_class(class, true)?;
        let mut names = names.iter().filter(|name| !name.starts_with('_')).take(MOST);
        names.find_map(|outer| {
            let listed = self.listed_names(self.value_under(class, outer)?)?;
            let has_it = !listed.is_empty() && listed.iter().all(|(_, names)| names.contains(name));
            has_it.then(|| Near { name: format!("{outer}.{name}"), index: self.lacking(class, outer) })
        })
    }

    /// The type of an attribute that is neither a method nor a slot.
    fn value_under(&self, class: u16, name: &str) -> Option<Ty> {
        let known = &self.out.known.classes[class as usize];
        let index = known.fields.iter().position(|field| self.tree.full_name(field.name) == name);
        match index {
            Some(index) => known.fields[index].ty.filter(|_| !self.has_slots(class)),
            None => {
                let mut shared = known.shared.iter();
                let root = shared.find(|shared| self.tree.symbols.name(shared.0) == name)?.1;
                self.out.module[root as usize].ty
            }
        }
    }
}
