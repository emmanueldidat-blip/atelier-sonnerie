use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

pub fn enregistrer_wav(
    chemin: &Path,
    pcm: &[i16],
    frequence: u32,
) -> io::Result<()> {
    let taille = u32::try_from(pcm.len())
        .ok()
        .and_then(|n| n.checked_mul(2))
        .filter(|&n| n <= u32::MAX - 36)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Son trop long"))?;

    let debit = frequence
        .checked_mul(2)
        .filter(|&n| n > 0)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Fréquence invalide"))?;

    let mut fichier = BufWriter::new(File::create(chemin)?);

    fichier.write_all(b"RIFF")?;
    fichier.write_all(&(36 + taille).to_le_bytes())?;
    fichier.write_all(b"WAVEfmt ")?;
    fichier.write_all(&16_u32.to_le_bytes())?;
    fichier.write_all(&1_u16.to_le_bytes())?; // Format PCM
    fichier.write_all(&1_u16.to_le_bytes())?; // Un canal (mono)
    fichier.write_all(&frequence.to_le_bytes())?;
    fichier.write_all(&debit.to_le_bytes())?;
    fichier.write_all(&2_u16.to_le_bytes())?; // Deux octets par échantillon
    fichier.write_all(&16_u16.to_le_bytes())?;
    fichier.write_all(b"data")?;
    fichier.write_all(&taille.to_le_bytes())?;

    for &echantillon in pcm {
        fichier.write_all(&echantillon.to_le_bytes())?;
    }

    fichier.flush()
}
