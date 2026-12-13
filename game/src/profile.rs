//! Local, versioned permanent run progression. No renderer or network dependency.
use crate::{Character, Game, Phase, CHARACTERS};
use std::{fs, io::{self, Read, Write}, path::Path};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Record {
    pub runs: u32,
    pub best_seconds: u32,
    pub best_kills: u32,
    pub mastery_xp: u32,
}
impl Record {
    pub fn mastery(&self) -> u32 { 1 + self.mastery_xp / 100 }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Profile {
    pub runs: u32,
    pub wins: u32,
    pub total_kills: u32,
    pub meme_points: u32,
    records: [Record; 5],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reward { pub points: u32, pub xp: u32, pub mastery: u32 }

impl Profile {
    fn index(c: Character) -> usize {
        CHARACTERS.iter().position(|&item| item == c).expect("catalogue character")
    }
    pub fn record(&self, c: Character) -> Record { self.records[Self::index(c)] }
    /// The client calls once per completed run, never while a run is active.
    pub fn finish(&mut self, game: &Game) -> Option<Reward> {
        if !matches!(game.phase, Phase::Victory | Phase::Defeat) { return None; }
        let won = game.phase == Phase::Victory;
        let seconds = game.seconds();
        let points = (game.kills / 10).saturating_add(seconds / 60)
            .saturating_add(if won { 50 } else { 0 });
        let xp = (game.kills / 5).saturating_add(seconds / 30)
            .saturating_add(if won { 50 } else { 0 });
        self.runs = self.runs.saturating_add(1);
        self.wins = self.wins.saturating_add(u32::from(won));
        self.total_kills = self.total_kills.saturating_add(game.kills);
        self.meme_points = self.meme_points.saturating_add(points);
        let r = &mut self.records[Self::index(game.player.character)];
        r.runs = r.runs.saturating_add(1);
        r.best_seconds = r.best_seconds.max(seconds);
        r.best_kills = r.best_kills.max(game.kills);
        r.mastery_xp = r.mastery_xp.saturating_add(xp);
        Some(Reward { points, xp, mastery: r.mastery() })
    }
    pub fn encode(&self) -> String {
        use std::fmt::Write as _;
        let mut s = format!("STS_PROFILE_V1 {} {} {} {}\n", self.runs, self.wins,
            self.total_kills, self.meme_points);
        for r in &self.records {
            let _ = writeln!(s, "{} {} {} {}", r.runs, r.best_seconds, r.best_kills, r.mastery_xp);
        }
        s
    }
    pub fn decode(s: &str) -> Option<Self> {
        if s.len() > 2048 { return None; }
        let mut p = s.split_whitespace();
        if p.next()? != "STS_PROFILE_V1" { return None; }
        let mut n = || p.next()?.parse::<u32>().ok();
        let mut profile = Self { runs: n()?, wins: n()?, total_kills: n()?,
            meme_points: n()?, ..Default::default() };
        for r in &mut profile.records {
            *r = Record { runs: n()?, best_seconds: n()?, best_kills: n()?, mastery_xp: n()? };
        }
        if p.next().is_some() || profile.wins > profile.runs ||
            profile.records.iter().fold(0u32, |sum, r| sum.saturating_add(r.runs)) != profile.runs {
            return None;
        }
        Some(profile)
    }
    pub fn load_from(path: &Path) -> io::Result<Self> {
        let mut s = String::new();
        fs::File::open(path)?.take(2049).read_to_string(&mut s)?;
        Self::decode(&s).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid profile"))
    }
    pub fn save_to(&self, path: &Path) -> io::Result<()> {
        let dir = path.parent().filter(|p| !p.as_os_str().is_empty())
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing profile directory"))?;
        fs::create_dir_all(dir)?;
        let tmp = path.with_extension("tmp");
        let result = (|| {
            let mut f = fs::File::create(&tmp)?;
            f.write_all(self.encode().as_bytes())?;
            f.sync_all()?;
            drop(f);
            fs::rename(&tmp, path)
        })();
        if result.is_err() { let _ = fs::remove_file(&tmp); }
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn completed_runs_reward_only_the_selected_character() {
        let mut p=Profile::default();
        let mut g=Game::new(1,Character::PakGemoy);
        g.kills=125;g.ticks=120*crate::TICKS_PER_SECOND;
        assert!(p.finish(&g).is_none());
        g.phase=Phase::Defeat;
        assert_eq!(p.finish(&g),Some(Reward{points:14,xp:29,mastery:1}));
        assert_eq!(p.record(Character::PakLurus),Record::default());
        g.phase=Phase::Victory;g.ticks=1200*crate::TICKS_PER_SECOND;
        let r=p.finish(&g).unwrap();
        assert_eq!(r.points,82);
        assert_eq!(r.xp,115);
        assert_eq!(r.mastery,2);
        assert_eq!(p.runs,2);assert_eq!(p.wins,1);
        assert_eq!(p.record(Character::PakGemoy).best_seconds,1200);
        assert_eq!(p.total_kills,250);
        assert_eq!(Profile::decode(&p.encode()),Some(p));
    }
    #[test]
    fn invalid_profile_is_rejected() {
        assert!(Profile::decode("STS_PROFILE_V2 0 0 0 0").is_none());
        assert!(Profile::decode("STS_PROFILE_V1 0 1 0 0 0 0 0 0").is_none());
        assert!(Profile::decode(&(Profile::default().encode()+"trailing")).is_none());
    }
    #[test]
    fn durable_profile_round_trip() {
        let dir=std::env::temp_dir().join(format!("sts-profile-test-{}",std::process::id()));
        let path=dir.join("profile.v1");
        let mut p=Profile::default();
        p.save_to(&path).unwrap();
        let mut g=Game::new(1,Character::SiTraktor);
        g.phase=Phase::Defeat;g.kills=20;
        p.finish(&g);
        p.save_to(&path).unwrap();
        assert_eq!(Profile::load_from(&path).unwrap(),p);
        let _=fs::remove_dir_all(dir);
    }
}
