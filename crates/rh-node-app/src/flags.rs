//! Country flags for the "Websites see" row: one 48x36 PNG per ISO 3166-1 alpha-2 code, built into the binary.
//! GPUI paints an `svg()` as a one-colour mask, so the flags are plain images, which keep their colours. Where they
//! come from and under which licence is in `assets/flags/README`.

use gpui::SharedString;

const PREFIX: &str = "flags/";
const SUFFIX: &str = ".png";

macro_rules! flags {
    ($($code:literal)*) => {
        &[$(($code, include_bytes!(concat!("../assets/flags/", $code, ".png")))),*]
    };
}

/// Sorted by code, which [`bytes`] relies on.
static FLAGS: &[(&str, &[u8])] = flags!(
    "ad" "ae" "af" "ag" "ai" "al" "am" "ao" "aq" "ar" "as" "at" "au" "aw" "ax" "az" "ba" "bb" "bd" "be" "bf"
    "bg" "bh" "bi" "bj" "bl" "bm" "bn" "bo" "bq" "br" "bs" "bt" "bv" "bw" "by" "bz" "ca" "cc" "cd" "cf" "cg"
    "ch" "ci" "ck" "cl" "cm" "cn" "co" "cr" "cu" "cv" "cw" "cx" "cy" "cz" "de" "dj" "dk" "dm" "do" "dz" "ec"
    "ee" "eg" "eh" "er" "es" "et" "fi" "fj" "fk" "fm" "fo" "fr" "ga" "gb" "gd" "ge" "gf" "gg" "gh" "gi" "gl"
    "gm" "gn" "gp" "gq" "gr" "gs" "gt" "gu" "gw" "gy" "hk" "hm" "hn" "hr" "ht" "hu" "id" "ie" "il" "im" "in"
    "io" "iq" "ir" "is" "it" "je" "jm" "jo" "jp" "ke" "kg" "kh" "ki" "km" "kn" "kp" "kr" "kw" "ky" "kz" "la"
    "lb" "lc" "li" "lk" "lr" "ls" "lt" "lu" "lv" "ly" "ma" "mc" "md" "me" "mf" "mg" "mh" "mk" "ml" "mm" "mn"
    "mo" "mp" "mq" "mr" "ms" "mt" "mu" "mv" "mw" "mx" "my" "mz" "na" "nc" "ne" "nf" "ng" "ni" "nl" "no" "np"
    "nr" "nu" "nz" "om" "pa" "pe" "pf" "pg" "ph" "pk" "pl" "pm" "pn" "pr" "ps" "pt" "pw" "py" "qa" "re" "ro"
    "rs" "ru" "rw" "sa" "sb" "sc" "sd" "se" "sg" "sh" "si" "sj" "sk" "sl" "sm" "sn" "so" "sr" "ss" "st" "sv"
    "sx" "sy" "sz" "tc" "td" "tf" "tg" "th" "tj" "tk" "tl" "tm" "tn" "to" "tr" "tt" "tv" "tw" "tz" "ua" "ug"
    "um" "us" "uy" "uz" "va" "vc" "ve" "vg" "vi" "vn" "vu" "wf" "ws" "ye" "yt" "za" "zm" "zw"
);

fn bytes(code: &str) -> Option<&'static [u8]> {
    let code = code.to_ascii_lowercase();

    FLAGS
        .binary_search_by_key(&code.as_str(), |(known, _)| *known)
        .ok()
        .map(|index| FLAGS[index].1)
}

/// The asset path of a country's flag, or `None` for a code without one (empty, `T1`, `XX`, anything unassigned):
/// the row then shows the code alone.
pub fn path(country: &str) -> Option<SharedString> {
    bytes(country).map(|_| format!("{PREFIX}{}{SUFFIX}", country.to_ascii_lowercase()).into())
}

/// The PNG behind an asset path made by [`path`].
pub fn load(asset: &str) -> Option<&'static [u8]> {
    bytes(asset.strip_prefix(PREFIX)?.strip_suffix(SUFFIX)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flag_is_picked_by_the_country_code_and_an_unknown_code_has_none() {
        // Nothing to show for a missing, malformed or unassigned code.
        for code in ["", "X", "XX", "T1", "ZZ", "DEU", "xk", " DE", "../DE"] {
            assert_eq!(path(code), None, "{code:?}");
        }

        // The trace gives upper case, the files are lower case.
        assert_eq!(path("DE").as_deref().map(AsRef::<str>::as_ref), Some("flags/de.png"));
        assert_eq!(path("hu").as_deref().map(AsRef::<str>::as_ref), Some("flags/hu.png"));
        assert!(load("flags/de.png").is_some_and(|png| png.starts_with(&[0x89, b'P', b'N', b'G'])));
        assert!(load("flags/xx.png").is_none());
        assert!(load("icons/Home.svg").is_none());
    }

    #[test]
    fn the_flag_table_is_sorted_and_complete() {
        assert!(
            FLAGS.windows(2).all(|pair| pair[0].0 < pair[1].0),
            "binary search needs it"
        );
        assert_eq!(FLAGS.len(), 249, "ISO 3166-1 alpha-2 has 249 assigned codes");
        assert!(
            FLAGS
                .iter()
                .all(|(code, _)| code.len() == 2 && code.bytes().all(|b| b.is_ascii_lowercase()))
        );
    }
}
