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
    talents: [u32; 3],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reward { pub points: u32, pub xp: u32, pub mastery: u32 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Talent { Vitality, Power, Charge }
impl Talent {
    pub const ALL: [Self; 3] = [Self::Vitality, Self::Power, Self::Charge];
    pub const MAX: u32 = 5;
    fn index(self) -> usize { match self { Self::Vitality=>0, Self::Power=>1, Self::Charge=>2 } }
    pub fn label(self) -> &'static str { match self { Self::Vitality=>"Iron Resolve", Self::Power=>"Meme Power", Self::Charge=>"Quick Charge" } }
    pub fn description(self) -> &'static str { match self { Self::Vitality=>"+8 starting HP / rank", Self::Power=>"+2 weapon damage / rank", Self::Charge=>"+10% starting ultimate / rank" } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purchase { Bought, Maxed, Insufficient }
pub const ACHIEVEMENTS: [(&str, &str); 6] = [
    ("First Steps", "Complete a run"), ("Still Standing", "Survive 5 minutes"),
    ("Meme Hunter", "500 total kills"), ("Absurdia Saved", "Win a run"),
    ("Veteran", "Reach mastery 3"), ("Full Roster", "Play all 5 characters"),
];

impl Profile {
    pub fn rank(&self, talent: Talent) -> u32 { self.talents[talent.index()] }
    pub fn price(&self, talent: Talent) -> Option<u32> {
        let rank=self.rank(talent);
        (rank<Talent::MAX).then_some(20+15*rank)
    }
    pub fn buy(&mut self, talent: Talent) -> Purchase {
        let Some(price)=self.price(talent) else { return Purchase::Maxed; };
        if self.meme_points<price {return Purchase::Insufficient;}
        self.meme_points-=price;
        self.talents[talent.index()]+=1;
        Purchase::Bought
    }
    /// Apply to a newly created run. No changes to in-run upgrade ranks.
    pub fn apply_starting_talents(&self, game: &mut Game) {
        let p=&mut game.player;
        p.max_hp=p.character.spec().hp+8.*self.rank(Talent::Vitality) as f32;
        p.hp=p.max_hp;
        p.build.bonus_damage=2.*self.rank(Talent::Power) as f32;
        p.ultimate_charge=10.*self.rank(Talent::Charge) as f32;
    }
    pub fn achievements(&self) -> [bool; 6] {
        [self.runs>0, self.records.iter().any(|r|r.best_seconds>=300),
         self.total_kills>=500, self.wins>0, self.records.iter().any(|r|r.mastery()>=3),
         self.records.iter().all(|r|r.runs>0)]
    }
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
        let mut s = format!("STS_PROFILE_V2 {} {} {} {}\n", self.runs, self.wins,
            self.total_kills, self.meme_points);
        for r in &self.records {
            let _ = writeln!(s, "{} {} {} {}", r.runs, r.best_seconds, r.best_kills, r.mastery_xp);
        }
        let _=writeln!(s, "{} {} {}", self.talents[0], self.talents[1], self.talents[2]);
        s
    }
    pub fn decode(s: &str) -> Option<Self> {
        if s.len() > 2048 { return None; }
        let mut p = s.split_whitespace();
        let v2=match p.next()? { "STS_PROFILE_V1"=>false, "STS_PROFILE_V2"=>true, _=>return None };
        let mut n = || p.next()?.parse::<u32>().ok();
        let mut profile = Self { runs: n()?, wins: n()?, total_kills: n()?,
            meme_points: n()?, ..Default::default() };
        for r in &mut profile.records {
            *r = Record { runs: n()?, best_seconds: n()?, best_kills: n()?, mastery_xp: n()? };
        }
        if v2 {
            for rank in &mut profile.talents {
                *rank=n()?;
                if *rank>Talent::MAX {return None;}
            }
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
    fn v1_save_migrates_and_v2_rejects_out_of_range_talents() {
        let old="STS_PROFILE_V1 1 0 42 75\n1 300 42 100\n0 0 0 0\n0 0 0 0\n0 0 0 0\n0 0 0 0\n";
        let p=Profile::decode(old).unwrap();
        assert_eq!(p.meme_points,75);assert_eq!(p.rank(Talent::Vitality),0);
        assert_eq!(p.record(Character::PakGemoy).mastery(),2);
        assert_eq!(Profile::decode(&p.encode()),Some(p.clone()));
        let bad=p.encode().trim_end_matches("0 0 0\n").to_owned()+"6 0 0\n";
        assert!(Profile::decode(&bad).is_none());
    }
    #[test]
    fn talent_purchase_is_capped_and_applies_to_new_run() {
        let mut p=Profile::default();
        assert_eq!(p.buy(Talent::Power),Purchase::Insufficient);
        p.meme_points=500;
        for _ in 0..5 {assert_eq!(p.buy(Talent::Power),Purchase::Bought);}
        assert_eq!(p.meme_points,250);
        assert_eq!(p.buy(Talent::Power),Purchase::Maxed);
        assert_eq!(p.buy(Talent::Vitality),Purchase::Bought);
        assert_eq!(p.buy(Talent::Charge),Purchase::Bought);
        let mut g=Game::new(1,Character::PakGemoy);
        p.apply_starting_talents(&mut g);
        assert_eq!(g.player.hp,123.);assert_eq!(g.player.max_hp,123.);
        assert_eq!(g.player.build.bonus_damage,10.);assert_eq!(g.player.ultimate_charge,10.);
        assert_eq!(g.player.build.weapon,1);
        assert_eq!(Profile::decode(&p.encode()),Some(p));
    }
    #[test]
    fn achievements_follow_completed_run_records() {
        let mut p=Profile::default();
        assert_eq!(p.achievements(),[false;6]);
        let mut g=Game::new(1,Character::PakGemoy);
        g.phase=Phase::Victory;g.kills=500;g.ticks=1200*crate::TICKS_PER_SECOND;
        p.finish(&g);p.finish(&g);
        assert_eq!(p.achievements(),[true,true,true,true,true,false]);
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
