//! Memoria unei redesenari: ce anume s-a aratat ultima data pe ecran.
//!
//! **Se strica astfel:** memoria se copiaza la clonarea desenului in loc sa
//! se imparta, si fiecare callback deseneaza cu memoria lui, pornita de la
//! zero. Atunci orice redesenare pare o schimbare de ecran, si ce se face
//! „doar la schimbare" se face mereu: bara laterala se asaza din nou dupa
//! regula imediat dupa ce omul apasase butonul de latime (Mihai, 2026-12-07).

use std::cell::Cell;
use std::rc::Rc;

/// O valoare pe care si-o amintesc **toate** clonele desenului.
///
/// Orice memorie a redesenarii (ecranul, limba textelor, cerul, banda) sta
/// intr-o `Memorie`, nu intr-un `Cell`: `deseneaza` se cloneaza la fiecare
/// legare de callback (`pe_stare!`), iar un `Cell<T: Copy>` captat pleaca in
/// clona ca **copie**.
pub struct Memorie<T: Copy>(Rc<Cell<T>>);

impl<T: Copy> Memorie<T> {
    pub fn noua(start: T) -> Self {
        Self(Rc::new(Cell::new(start)))
    }

    pub fn ia(&self) -> T {
        self.0.get()
    }

    pub fn pune(&self, v: T) {
        self.0.set(v);
    }
}

impl<T: Copy + PartialEq> Memorie<T> {
    /// `true` daca valoarea e alta decat cea tinuta minte; o si tine minte.
    pub fn s_a_schimbat(&self, v: T) -> bool {
        if self.0.get() == v {
            return false;
        }
        self.0.set(v);
        true
    }
}

// de mana: clona imparte celula, nu o copiaza. Asta e tot rostul tipului.
impl<T: Copy> Clone for Memorie<T> {
    fn clone(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}

#[cfg(test)]
mod teste {
    use super::*;

    #[test]
    fn clona_imparte_aceeasi_memorie() {
        let a = Memorie::noua(None::<u8>);
        let b = a.clone();
        assert!(a.s_a_schimbat(Some(1)));
        assert_eq!(b.ia(), Some(1), "clona vede ce a scris originalul");
        assert!(
            !b.s_a_schimbat(Some(1)),
            "a doua redesenare nu mai e o schimbare, oricare clona o face"
        );
    }

    #[test]
    fn aceeasi_valoare_nu_e_schimbare() {
        let m = Memorie::noua(0u32);
        assert!(!m.s_a_schimbat(0));
        assert!(m.s_a_schimbat(7));
        assert_eq!(m.ia(), 7);
        m.pune(9);
        assert_eq!(m.ia(), 9);
    }
}
