//! Prangri-specific `WorldPack` (`skyrail` monorail runner + `prism` 9x9 optical Match-3).

use crate::core::sim::{
    BlitzMutator, BomberMutator, BowlMutator, BreakerMutator, BurstMutator, ChefMutator,
    ClimbMutator, CrossMutator, CycleMutator, DashMutator, DefendMutator, DigMutator, DiscMutator,
    DiveMutator, DomeMutator, DriftMutator, FortMutator, GolfMutator, HeliMutator, HockeyMutator,
    HopMutator, InvadeMutator, JoustMutator, LanderMutator, LiftMutator, LodeMutator,
    Match3Mutator, MazeMutator, MeteorMutator, MissileMutator, PinballMutator, PipeMutator,
    PoolMutator, RaidMutator, RallyMutator, RollMutator, RoverMutator, RunnerMutator, ServeMutator,
    SliceMutator, SlideMutator, StackMutator, StarMutator, SweepMutator, TankMutator, TowerMutator,
    VialMutator, ViperMutator, VortexMutator, WorldOptics, WorldPack,
};

/// Clean-room Prangri biome definitions for `skyrail` and `prism`.
#[derive(Debug, Clone, Copy, Default)]
pub struct PrangriWorld;

impl WorldPack for PrangriWorld {
    fn runner_title(self) -> &'static str {
        "GLASS SKYRAIL"
    }

    fn match3_title(self) -> &'static str {
        "OPTICAL PRISM"
    }

    fn breaker_title(self) -> &'static str {
        "PRISM SHATTER"
    }

    fn tower_title(self) -> &'static str {
        "PRISM BEACON"
    }

    fn pinball_title(self) -> &'static str {
        "PRISM RICOCHET"
    }

    fn drift_title(self) -> &'static str {
        "PRISM APEX"
    }

    fn star_title(self) -> &'static str {
        "PRISM PULSAR"
    }

    fn golf_title(self) -> &'static str {
        "PRISM PUTT"
    }

    fn pool_title(self) -> &'static str {
        "PRISM CUE"
    }

    fn bowl_title(self) -> &'static str {
        "PRISM BOWL"
    }

    fn hockey_title(self) -> &'static str {
        "PRISM RINK"
    }

    fn stack_title(self) -> &'static str {
        "PRISM STACK"
    }

    fn maze_title(self) -> &'static str {
        "PRISM MAZE"
    }

    fn cycle_title(self) -> &'static str {
        "PRISM CYCLE"
    }

    fn roll_title(self) -> &'static str {
        "PRISM ROLL"
    }

    fn cross_title(self) -> &'static str {
        "PRISM CROSS"
    }

    fn tank_title(self) -> &'static str {
        "PRISM TANK"
    }

    fn hop_title(self) -> &'static str {
        "PRISM HOP"
    }

    fn invade_title(self) -> &'static str {
        "PRISM INVADE"
    }

    fn bomber_title(self) -> &'static str {
        "PRISM BOMBER"
    }

    fn meteor_title(self) -> &'static str {
        "PRISM METEOR"
    }

    fn missile_title(self) -> &'static str {
        "PRISM MISSILE"
    }

    fn lander_title(self) -> &'static str {
        "PRISM LANDER"
    }

    fn viper_title(self) -> &'static str {
        "PRISM VIPER"
    }

    fn vortex_title(self) -> &'static str {
        "PRISM VORTEX"
    }

    fn dig_title(self) -> &'static str {
        "PRISM DIG"
    }

    fn defend_title(self) -> &'static str {
        "PRISM DEFEND"
    }

    fn joust_title(self) -> &'static str {
        "PRISM JOUST"
    }

    fn climb_title(self) -> &'static str {
        "PRISM CLIMB"
    }

    fn blitz_title(self) -> &'static str {
        "PRISM BLITZ"
    }

    fn slice_title(self) -> &'static str {
        "PRISM SLICE"
    }

    fn burst_title(self) -> &'static str {
        "PRISM BURST"
    }

    fn dash_title(self) -> &'static str {
        "PRISM DASH"
    }

    fn slide_title(self) -> &'static str {
        "PRISM SLIDE"
    }

    fn vial_title(self) -> &'static str {
        "PRISM VIAL"
    }

    fn raid_title(self) -> &'static str {
        "PRISM RAID"
    }

    fn lode_title(self) -> &'static str {
        "PRISM LODE"
    }

    fn rover_title(self) -> &'static str {
        "PRISM ROVER"
    }

    fn heli_title(self) -> &'static str {
        "PRISM HELI"
    }

    fn lift_title(self) -> &'static str {
        "PRISM LIFT"
    }

    fn dive_title(self) -> &'static str {
        "PRISM DIVE"
    }

    fn dome_title(self) -> &'static str {
        "PRISM DOME"
    }

    fn fort_title(self) -> &'static str {
        "PRISM FORT"
    }

    fn disc_title(self) -> &'static str {
        "PRISM DISC"
    }

    fn chef_title(self) -> &'static str {
        "PRISM CHEF"
    }

    fn serve_title(self) -> &'static str {
        "PRISM SERVE"
    }

    fn rally_title(self) -> &'static str {
        "PRISM RALLY"
    }

    fn pipe_title(self) -> &'static str {
        "PRISM PIPE"
    }

    fn sweep_title(self) -> &'static str {
        "PRISM SWEEP"
    }

    fn runner_mutator(self) -> RunnerMutator {
        RunnerMutator::ShatterSkyway
    }

    fn match3_mutator(self) -> Match3Mutator {
        Match3Mutator::MirrorBeams
    }

    fn breaker_mutator(self) -> BreakerMutator {
        BreakerMutator::RefractSplit
    }

    fn tower_mutator(self) -> TowerMutator {
        TowerMutator::RefractChain
    }

    fn pinball_mutator(self) -> PinballMutator {
        PinballMutator::ChromaticSplit
    }

    fn drift_mutator(self) -> DriftMutator {
        DriftMutator::GhostSplit
    }

    fn star_mutator(self) -> StarMutator {
        StarMutator::RefractSpread
    }

    fn golf_mutator(self) -> GolfMutator {
        GolfMutator::PortalPair
    }

    fn pool_mutator(self) -> PoolMutator {
        PoolMutator::RefractBank
    }

    fn bowl_mutator(self) -> BowlMutator {
        BowlMutator::RefractSplit
    }

    fn hockey_mutator(self) -> HockeyMutator {
        HockeyMutator::RefractSplit
    }

    fn stack_mutator(self) -> StackMutator {
        StackMutator::ChromaticCascade
    }

    fn maze_mutator(self) -> MazeMutator {
        MazeMutator::PrismWarp
    }

    fn cycle_mutator(self) -> CycleMutator {
        CycleMutator::PrismPhase
    }

    fn roll_mutator(self) -> RollMutator {
        RollMutator::PrismHop
    }

    fn cross_mutator(self) -> CrossMutator {
        CrossMutator::PrismBlink
    }

    fn tank_mutator(self) -> TankMutator {
        TankMutator::PrismRicochet
    }

    fn hop_mutator(self) -> HopMutator {
        HopMutator::PrismApex
    }

    fn invade_mutator(self) -> InvadeMutator {
        InvadeMutator::PrismSplit
    }

    fn bomber_mutator(self) -> BomberMutator {
        BomberMutator::PrismCross
    }

    fn meteor_mutator(self) -> MeteorMutator {
        MeteorMutator::PrismSpread
    }

    fn missile_mutator(self) -> MissileMutator {
        MissileMutator::PrismLens
    }

    fn lander_mutator(self) -> LanderMutator {
        LanderMutator::PrismGlide
    }

    fn viper_mutator(self) -> ViperMutator {
        ViperMutator::PrismTwin
    }

    fn vortex_mutator(self) -> VortexMutator {
        VortexMutator::PrismEcho
    }

    fn dig_mutator(self) -> DigMutator {
        DigMutator::PrismPulse
    }

    fn defend_mutator(self) -> DefendMutator {
        DefendMutator::PrismWarp
    }

    fn joust_mutator(self) -> JoustMutator {
        JoustMutator::PrismDive
    }

    fn climb_mutator(self) -> ClimbMutator {
        ClimbMutator::PrismLift
    }

    fn blitz_mutator(self) -> BlitzMutator {
        BlitzMutator::PrismOrbit
    }

    fn slice_mutator(self) -> SliceMutator {
        SliceMutator::PrismCut
    }

    fn burst_mutator(self) -> BurstMutator {
        BurstMutator::PrismLaser
    }

    fn dash_mutator(self) -> DashMutator {
        DashMutator::PrismShift
    }

    fn slide_mutator(self) -> SlideMutator {
        SlideMutator::PrismFreeze
    }

    fn vial_mutator(self) -> VialMutator {
        VialMutator::PrismPurge
    }

    fn raid_mutator(self) -> RaidMutator {
        RaidMutator::PrismStealth
    }

    fn lode_mutator(self) -> LodeMutator {
        LodeMutator::PrismMagnet
    }

    fn rover_mutator(self) -> RoverMutator {
        RoverMutator::PrismBeam
    }

    fn heli_mutator(self) -> HeliMutator {
        HeliMutator::PrismLift
    }

    fn lift_mutator(self) -> LiftMutator {
        LiftMutator::PrismCloak
    }

    fn dive_mutator(self) -> DiveMutator {
        DiveMutator::PrismBubble
    }

    fn dome_mutator(self) -> DomeMutator {
        DomeMutator::PrismOrbit
    }

    fn fort_mutator(self) -> FortMutator {
        FortMutator::PrismShadow
    }

    fn disc_mutator(self) -> DiscMutator {
        DiscMutator::PrismDeflect
    }

    fn chef_mutator(self) -> ChefMutator {
        ChefMutator::PrismSpice
    }

    fn serve_mutator(self) -> ServeMutator {
        ServeMutator::PrismDecoy
    }

    fn rally_mutator(self) -> RallyMutator {
        RallyMutator::PrismRadar
    }

    fn pipe_mutator(self) -> PipeMutator {
        PipeMutator::PrismFlush
    }

    fn sweep_mutator(self) -> SweepMutator {
        SweepMutator::PrismChord
    }

    fn runner_bg_fog(self) -> [f32; 3] {
        [0.016, 0.024, 0.048]
    }

    fn runner_light(self) -> [f32; 3] {
        [1.0, 0.96, 0.94]
    }

    fn runner_rail_color(self) -> [f32; 3] {
        [0.18, 0.26, 0.36]
    }

    fn runner_train_color(self) -> [f32; 3] {
        [0.042, 0.055, 0.082]
    }

    fn runner_courier_armor(self) -> [f32; 3] {
        [0.055, 0.068, 0.095]
    }

    fn runner_courier_visor(self) -> [f32; 3] {
        [0.14, 0.78, 1.00]
    }

    fn runner_scarf_color(self) -> [f32; 3] {
        [0.96, 0.34, 0.72]
    }

    fn runner_puddle_strength(self) -> f32 {
        0.90
    }

    fn match3_grid_size(self) -> usize {
        9
    }

    fn match3_gem_palette(self, cvd_safe: bool) -> [[f32; 3]; 6] {
        if cvd_safe {
            [
                [0.98, 0.94, 0.96],
                [0.00, 0.45, 0.70],
                [0.95, 0.62, 0.00],
                [0.00, 0.64, 0.44],
                [0.86, 0.54, 0.80],
                [0.18, 0.22, 0.30],
            ]
        } else {
            [
                [0.98, 0.30, 0.58], // Magenta acrylic
                [0.14, 0.76, 0.98], // Cyan prism
                [0.98, 0.88, 0.24], // Solar quartz
                [0.18, 0.90, 0.64], // Mint lens
                [0.64, 0.44, 0.98], // Indigo glass
                [0.96, 0.97, 1.00], // Frost crown
            ]
        }
    }

    fn match3_board_color(self) -> [f32; 3] {
        [0.08, 0.11, 0.17]
    }

    fn match3_seal_color(self) -> [f32; 3] {
        [0.32, 0.88, 0.98]
    }

    fn match3_taint_color(self) -> [f32; 3] {
        [0.88, 0.24, 0.52]
    }

    fn runner_caption_start(self) -> &'static str {
        "Swipe or use Arrows/WASD. Space jumps decks, Down rolls, B deploys Board."
    }

    fn match3_caption_start(self) -> &'static str {
        "Drag or tap adjacent prisms (9x9 grid). Clear seals and split chromatic beams."
    }

    fn breaker_caption_start(self) -> &'static str {
        "Move mouse/touch or Arrows/AD. Space/click launches prism ray or lasers."
    }

    fn tower_caption_start(self) -> &'static str {
        "Move pointer or Arrows/WASD. Space/click builds Prism Spire; B/1-4 picks tower."
    }

    fn pinball_caption_start(self) -> &'static str {
        "Space/Down launches plunger. Left/Right (A/D or Z//) flip; B nudges."
    }

    fn drift_caption_start(self) -> &'static str {
        "Up/W accelerates, Left/Right steer, Space drifts, B fires Nitro."
    }

    fn star_caption_start(self) -> &'static str {
        "Arrows/WASD fly, Space fires chromatic lasers, B triggers Nova Roll."
    }

    fn golf_caption_start(self) -> &'static str {
        "Arrows/pointer aim, Up/Down adjust power, Space/click putts, B toggles Precision Grip."
    }

    fn pool_caption_start(self) -> &'static str {
        "Arrows/pointer aim, Up/Down power, Space/click shoots, B toggles Fine Aim."
    }

    fn bowl_caption_start(self) -> &'static str {
        "Arrows/pointer aim and spin, Up/Down power, Space/click bowls, B toggles Refract Split."
    }

    fn hockey_caption_start(self) -> &'static str {
        "Mouse or WASD/Arrows steer mallet, Space/click arms Prism Surge, B toggles guide. First to 7."
    }

    fn stack_caption_start(self) -> &'static str {
        "A/D shift, W/Up rotate, S/Down soft drop, Space hard drop, B Chromatic Surge. 40 lines."
    }

    fn maze_caption_start(self) -> &'static str {
        "WASD/Arrows move, collect Power Cores to stun Sentinels, B Prism Warp. Clear the maze."
    }

    fn cycle_caption_start(self) -> &'static str {
        "A/D or Left/Right steer 90 deg, W/Up turbo, Space/B Prism Phase passes ribbons."
    }

    fn roll_caption_start(self) -> &'static str {
        "WASD/Arrows tilt marble, Space/B triggers Prism Hop over gaps. Reach the vortex."
    }

    fn cross_caption_start(self) -> &'static str {
        "WASD/Arrows hop lanes, Space/B triggers Prism Blink forward 2 lanes. Reach sanctuary."
    }

    fn tank_caption_start(self) -> &'static str {
        "Arrows/WASD drive and steer, Space/click fires shell, B activates Prism Ricochet."
    }

    fn hop_caption_start(self) -> &'static str {
        "WASD/Arrows hop diagonals across the pyramid, Space/B triggers Prism Apex warp."
    }

    fn invade_caption_start(self) -> &'static str {
        "Arrows/AD strafe, Space/click fires plasma, B triggers Prism Split fan."
    }

    fn bomber_caption_start(self) -> &'static str {
        "WASD/Arrows move, Space/click drops bomb, B activates Prism Cross."
    }

    fn meteor_caption_start(self) -> &'static str {
        "A/D rotate, W/Up thrust, Space/click fires plasma, B activates Prism Spread."
    }

    fn missile_caption_start(self) -> &'static str {
        "Mouse or WASD/Arrows aim reticle, Space/click launches interceptor, B activates Prism Lens."
    }

    fn lander_caption_start(self) -> &'static str {
        "A/D tilt, Space/W thrusts, S levels, B activates Prism Glide."
    }

    fn viper_caption_start(self) -> &'static str {
        "Mouse or WASD/Arrows move turret, Space/click fires, B activates Prism Twin."
    }

    fn vortex_caption_start(self) -> &'static str {
        "A/D or mouse orbits rim, Space/click fires, B triggers Prism Echo."
    }

    fn dig_caption_start(self) -> &'static str {
        "WASD/Arrows tunnel, Space/click pumps harpoon, B triggers Prism Pulse."
    }

    fn defend_caption_start(self) -> &'static str {
        "A/D thrust, W/S altitude, Space/click fires plasma, B activates Prism Warp."
    }

    fn joust_caption_start(self) -> &'static str {
        "A/D steer, Space/W flaps wings, S dives, B activates Prism Dive."
    }

    fn climb_caption_start(self) -> &'static str {
        "A/D run girders, W/S climb ladders, Space jumps barrels, B activates Prism Lift."
    }

    fn blitz_caption_start(self) -> &'static str {
        "WASD/Arrows move and aim, Space/click fires plasma, B activates Prism Orbit."
    }

    fn slice_caption_start(self) -> &'static str {
        "WASD/Arrows move, Space+direction carves territory, Shift/B activates Prism Cut."
    }

    fn burst_caption_start(self) -> &'static str {
        "A/D or Arrows aim cannon, Space fires orb, B fires Prism Laser column clear."
    }

    fn dash_caption_start(self) -> &'static str {
        "WASD/Arrows dig caverns, push boulders, gather gems; B triggers Prism Shift."
    }

    fn slide_caption_start(self) -> &'static str {
        "WASD/Arrows move, Space kicks or shatters ice blocks, B triggers Prism Freeze."
    }

    fn vial_caption_start(self) -> &'static str {
        "A/D move capsule, Space rotates, S soft-drops, W hard-drops, B triggers Prism Purge."
    }

    fn raid_caption_start(self) -> &'static str {
        "A/D bank jet, W/S throttle, Space fires plasma, B triggers Prism Stealth."
    }

    fn lode_caption_start(self) -> &'static str {
        "A/D move, W/S climb, Space digs ahead, B triggers Prism Magnet."
    }

    fn rover_caption_start(self) -> &'static str {
        "A/D speed, W/Up jumps craters, Space fires dual plasma, B triggers Prism Beam."
    }

    fn heli_caption_start(self) -> &'static str {
        "A/D fly, W/S climb or descend, Space fires cannon, B triggers Prism Lift."
    }

    fn lift_caption_start(self) -> &'static str {
        "A/D move, W/S ride lifts or duck, Space fires pulse, B triggers Prism Cloak."
    }

    fn dive_caption_start(self) -> &'static str {
        "WASD/Arrows swim, Space fires torpedo, B triggers Prism Bubble."
    }

    fn dome_caption_start(self) -> &'static str {
        "A/D rotate, W/Up thrust, Space fires plasma, B triggers Prism Orbit."
    }

    fn fort_caption_start(self) -> &'static str {
        "A/D bank, W/Up climb altitude, Space fires plasma, B triggers Prism Shadow."
    }

    fn disc_caption_start(self) -> &'static str {
        "A/D move deck, Space throws disc, S parries, B triggers Prism Deflect."
    }

    fn chef_caption_start(self) -> &'static str {
        "A/D walk, W/S ladders, E pepper cloud, B triggers Prism Spice."
    }

    fn serve_caption_start(self) -> &'static str {
        "W/S switch bars, A/D slide, E pours mug, B triggers Prism Decoy."
    }

    fn rally_caption_start(self) -> &'static str {
        "WASD drive, E smoke screen, B triggers Prism Radar."
    }

    fn pipe_caption_start(self) -> &'static str {
        "WASD move cursor, E places pipe, B triggers Prism Flush."
    }

    fn sweep_caption_start(self) -> &'static str {
        "A/D X, Down Y, Space reveal, E flag, B triggers Prism Chord."
    }

    fn runner_easter_egg_label(self) -> &'static str {
        "PN-09"
    }

    fn optics(self, cvd_safe: bool) -> WorldOptics {
        if cvd_safe {
            WorldOptics {
                primary: [0.34, 0.71, 0.91],
                secondary: [0.90, 0.62, 0.00],
                hazard: [0.80, 0.47, 0.65],
                iso: [0.00, 0.62, 0.45],
                rain: [0.72, 0.84, 0.96],
            }
        } else {
            WorldOptics {
                primary: [0.84, 0.95, 1.0],
                secondary: [0.28, 0.86, 1.0],
                hazard: [1.0, 0.16, 0.30],
                iso: [0.68, 0.90, 1.0],
                rain: [0.74, 0.88, 1.0],
            }
        }
    }
}
