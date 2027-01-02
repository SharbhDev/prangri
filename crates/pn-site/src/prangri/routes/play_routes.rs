//! Arcade hub, studio, and game routes.

use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn insert_play_routes(
    ctx: &ShellCtx<'_>,
    proofs: &ProofBundle,
    target: SiteTarget,
    resolver: &UrlResolver,
    pages: &mut BTreeMap<String, String>,
    arcade: Option<&ArcadeAssets>,
    island: Option<&IslandAssets>,
    flagship: Option<&FlagshipAssets>,
    island_enabled: bool,
) {
    // Zero-JS Prangri Arcade Hub (/play/) + Live Rust-WASM Studio (/play/studio/) + 6 WebGL2 games
    pages.insert(
        "/play/".to_owned(),
        page_shell(
            ctx,
            "/play/",
            "Prangri Arcade Hub",
            "Live Rust-WASM SBC studio and six interactive 3D WebGL2 safety games for Prangri.",
            false,
            &render_play_hub(island_enabled, resolver),
        ),
    );
    {
        let studio_body = render_studio_page(proofs, island.is_some(), resolver);
        let (script, footer_mode) = if let Some(assets) = island {
            (
                format!(
                    "<script type=\"module\" data-island=\"studio\" src=\"{}\" integrity=\"{}\" crossorigin=\"anonymous\" data-wasm-url=\"{}\" data-wasm-integrity=\"{}\"></script>\n",
                    html_escape(&resolver.asset(&assets.boot_rel)),
                    html_escape(&assets.boot_sri),
                    html_escape(&resolver.asset(&assets.wasm_rel)),
                    html_escape(&assets.wasm_sri),
                ),
                Some("Scoped Rust-WASM Studio"),
            )
        } else {
            (String::new(), None)
        };
        pages.insert(
            "/play/studio/".to_owned(),
            page_shell_with_meta(
                ctx,
                "/play/studio/",
                "Live WASM Studio",
                "Event-driven pure-Rust pn-sbc studio rendering 48 CVD theme states, RGB565, and live pixeldiff heatmaps.",
                &studio_body,
                ShellMeta {
                    og_image: Some("og/studio.png"),
                    extra_script: &script,
                    footer_mode,
                    ..ShellMeta::default()
                },
            ),
        );
    }
    for &(slug, gid, title, desc) in ARCADE_TITLES {
        let route = format!("/play/{slug}/");
        let body = render_arcade_game_page(slug, arcade.is_some(), resolver);
        let (script, footer_mode) = if let Some(assets) = arcade {
            (
                format!(
                    "<script type=\"module\" src=\"{}\" integrity=\"{}\" crossorigin=\"anonymous\" data-game-id=\"{gid}\" data-wasm-url=\"{}\" data-wasm-integrity=\"{}\"></script>\n",
                    html_escape(&resolver.asset("arcade/boot.js")),
                    html_escape(&assets.boot_sri),
                    html_escape(&resolver.asset("arcade/pn_arcade.wasm")),
                    html_escape(&assets.wasm_sri),
                ),
                Some("Scoped WebGL2 Arcade"),
            )
        } else {
            (String::new(), None)
        };
        pages.insert(
            route.clone(),
            page_shell_with_meta(
                ctx,
                &route,
                title,
                desc,
                &body,
                ShellMeta {
                    extra_script: &script,
                    footer_mode,
                    ..ShellMeta::default()
                },
            ),
        );
    }
    for &(slug, gid, grid, title, desc) in &[
        (
            "skyrail",
            1u32,
            8u32,
            "GLASS SKYRAIL",
            "Tier-2 3-lane WebGL2 PBR endless runner for Prangri.",
        ),
        (
            "prism",
            2u32,
            9u32,
            "OPTICAL PRISM",
            "Tier-2 refractive 9x9 WebGL2 PBR match-3 for Prangri.",
        ),
        (
            "shatter",
            3u32,
            8u32,
            "PRISM SHATTER",
            "Tier-2 3D physics WebGL2 PBR brick-breaker for Prangri.",
        ),
        (
            "beacon",
            4u32,
            8u32,
            "PRISM BEACON",
            "Tier-2 3D Tactical Tower Defense with chained Prism Spires for Prangri.",
        ),
        (
            "ricochet",
            5u32,
            8u32,
            "PRISM RICOCHET",
            "Tier-2 3D Tactical Pinball with Chromatic Split twin balls for Prangri.",
        ),
        (
            "apex",
            6u32,
            8u32,
            "PRISM APEX",
            "Tier-2 3D isometric drift racer with Chromatic GhostSplit for Prangri.",
        ),
        (
            "pulsar",
            7u32,
            8u32,
            "PRISM PULSAR",
            "Tier-2 3D space rail-shooter with RefractSpread triple lasers for Prangri.",
        ),
        (
            "prismputt",
            8u32,
            8u32,
            "PRISM PUTT",
            "Tier-2 3D isometric mini-golf with PortalPair warp pads for Prangri.",
        ),
        (
            "prismcue",
            9u32,
            8u32,
            "PRISM CUE",
            "Tier-2 3D isometric billiards with RefractBank pocket magnetism for Prangri.",
        ),
        (
            "prismbowl",
            10u32,
            8u32,
            "PRISM BOWL",
            "Tier-2 3D ten-pin bowling with Refract Split pin magnet physics for Prangri.",
        ),
        (
            "prismrink",
            11u32,
            8u32,
            "PRISM RINK",
            "Tier-2 3D air hockey with Refract Split prism bumpers for Prangri.",
        ),
        (
            "prismstack",
            12u32,
            8u32,
            "PRISM STACK",
            "Tier-2 3D tetromino stacker with Chromatic Cascade bonuses for Prangri.",
        ),
        (
            "prismmaze",
            13u32,
            8u32,
            "PRISM MAZE",
            "Tier-2 3D neon maze with Power Cores, 4 AI Sentinels, and Prism Warp phase-blink.",
        ),
        (
            "prismcycle",
            14u32,
            8u32,
            "PRISM CYCLE",
            "Tier-2 3D neon light-cycles arena with 3 AI rivals and Prism Phase.",
        ),
        (
            "prismroll",
            15u32,
            8u32,
            "PRISM ROLL",
            "Tier-2 3D neon marble sky-run with moving bridges, gems, and Prism Hop.",
        ),
        (
            "prismcross",
            16u32,
            8u32,
            "PRISM CROSS",
            "Tier-2 3D neon lane-hopper with hover-traffic, plasma river rafts, and Prism Blink.",
        ),
        (
            "prismtank",
            17u32,
            8u32,
            "PRISM TANK",
            "Tier-2 3D neon tank arena with ricochet shells, cover monoliths, and Prism Ricochet.",
        ),
        (
            "prismhop",
            18u32,
            8u32,
            "PRISM HOP",
            "Tier-2 3D neon iso-pyramid with Warp Discs, chasing orbs, and Prism Apex.",
        ),
        (
            "prisminvade",
            19u32,
            8u32,
            "PRISM INVADE",
            "Tier-2 3D neon formation invaders with diving raiders, bunkers, and Prism Split.",
        ),
        (
            "prismbomber",
            20u32,
            8u32,
            "PRISM BOMBER",
            "Tier-2 3D neon grid bomber with chain blasts, hover-drones, and Prism Cross.",
        ),
        (
            "prismmeteor",
            21u32,
            8u32,
            "PRISM METEOR",
            "Tier-2 3D toroidal meteor field with 3-tier splits, saucers, and Prism Spread.",
        ),
        (
            "prismmissile",
            22u32,
            8u32,
            "PRISM MISSILE",
            "Tier-2 3D missile defense with 6 geodesic cities, MIRV splitters, and Prism Lens.",
        ),
        (
            "prismlander",
            23u32,
            8u32,
            "PRISM LANDER",
            "Tier-2 3D lunar descent with crosswind, finite fuel, 3 landing pads, and Prism Glide.",
        ),
        (
            "prismviper",
            24u32,
            8u32,
            "PRISM VIPER",
            "Tier-2 3D centipede shooter with splitting chains, fungal crystals, spider bonus, and Prism Twin.",
        ),
        (
            "prismvortex",
            25u32,
            8u32,
            "PRISM VORTEX",
            "Tier-2 3D tube shooter with 12-lane web tunnels, Flippers, Tankers, Pulsars, and Prism Echo.",
        ),
        (
            "prismdig",
            26u32,
            8u32,
            "PRISM DIG",
            "Tier-2 3D subterranean tunneler with strata carving, harpoon inflation, falling boulders, and Prism Pulse.",
        ),
        (
            "prismdefend",
            27u32,
            8u32,
            "PRISM DEFEND",
            "Tier-2 3D wrap-around planet defender with colonist rescue, Landers, Mutants, minimap radar, and Prism Warp.",
        ),
        (
            "prismjoust",
            28u32,
            8u32,
            "PRISM JOUST",
            "Tier-2 3D aerial lance dueler with suspended neon platforms, hatching eggs, rival knights, and Prism Dive.",
        ),
        (
            "prismclimb",
            29u32,
            8u32,
            "PRISM CLIMB",
            "Tier-2 3D neon girder climber with sloped decks, plasma ladders, rolling energy barrels, Neon Hammer, and Prism Lift.",
        ),
        (
            "prismblitz",
            30u32,
            8u32,
            "PRISM BLITZ",
            "Tier-2 3D neon arena survivor with Grunt drones, knockback Hulks, Electrode pylons, ally rescue chains, and Prism Orbit.",
        ),
        (
            "prismslice",
            31u32,
            8u32,
            "PRISM SLICE",
            "Tier-2 3D neon territory slicer with perimeter Sparx drones, roaming Qix core, flood-fill claims, and Prism Cut.",
        ),
        (
            "prismburst",
            32u32,
            8u32,
            "PRISM BURST",
            "Tier-2 3D neon odd-r hex orb cannon with bank-shot aim guide, BFS cluster clear, ceiling anchor drops, and Prism Laser.",
        ),
        (
            "prismdash",
            33u32,
            8u32,
            "PRISM DASH",
            "Tier-2 3D neon subterranean cavern digger with falling boulders, diagonal roll physics, firefly patrols, and Prism Shift.",
        ),
        (
            "prismslide",
            34u32,
            8u32,
            "PRISM SLIDE",
            "Tier-2 3D neon ice-block slider arena with kickable sliding blocks, drone crush chains, diamond triad bonus, and Prism Freeze.",
        ),
        (
            "prismvial",
            35u32,
            8u32,
            "PRISM VIAL",
            "Tier-2 3D neon capsule-and-virus purge chamber with 4-cell run clears, floating-pill gravity cascades, and Prism Purge.",
        ),
        (
            "prismraid",
            36u32,
            8u32,
            "PRISM RAID",
            "Tier-2 3D vertical-scrolling canyon jet raid with banking channels, fuel depots, bridge runs, and Prism Stealth.",
        ),
        (
            "prismlode",
            37u32,
            8u32,
            "PRISM LODE",
            "Tier-2 3D neon dig-and-escape vault platformer with brick pits, patrolling sentries, gold exits, and Prism Magnet.",
        ),
        (
            "prismrover",
            38u32,
            8u32,
            "PRISM ROVER",
            "Tier-2 3D side-scrolling lunar patrol buggy with crater jumps, boulders, saucers, twin cannons, and Prism Beam.",
        ),
        (
            "prismheli",
            39u32,
            8u32,
            "PRISM HELI",
            "Tier-2 3D side-view rescue helicopter with bunker cracking, hostage airlift, AA tanks, drones, and Prism Lift.",
        ),
        (
            "prismlift",
            40u32,
            8u32,
            "PRISM LIFT",
            "Tier-2 3D multi-floor skyscraper spy heist with elevator shafts, red intel doors, guards, and Prism Cloak.",
        ),
        (
            "prismdive",
            41u32,
            8u32,
            "PRISM DIVE",
            "Tier-2 3D deep-sea submarine rescue with oxygen surfacing, divers, sharks, patrol subs, and Prism Bubble.",
        ),
        (
            "prismdome",
            42u32,
            8u32,
            "PRISM DOME",
            "Tier-2 3D orbital ring siege with 3 concentric counter-rotating shields, central plasma core, homing mines, and Prism Orbit.",
        ),
        (
            "prismfort",
            43u32,
            8u32,
            "PRISM FORT",
            "Tier-2 3D isometric fortress trench assault with altitude shadow, barrier gates, fuel silos, turrets, and Prism Shadow.",
        ),
        (
            "prismdisc",
            44u32,
            8u32,
            "PRISM DISC",
            "Tier-2 3D dual-court light-disc duel with bank-shot ricochets, shatterable barrier shields, parry deflects, and Prism Deflect.",
        ),
        (
            "prismchef",
            45u32,
            8u32,
            "PRISM CHEF",
            "Tier-2 3D multi-floor girder kitchen slab-cascade platformer with ladders, pepper cloud stuns, chasing drones, and Prism Spice.",
        ),
        (
            "prismserve",
            46u32,
            8u32,
            "PRISM SERVE",
            "Tier-2 3D parallel-counter synth-bar arcade with advancing patrons, sliding energy mugs, returning empty catches, and Prism Decoy.",
        ),
        (
            "prismrally",
            47u32,
            8u32,
            "PRISM RALLY",
            "Tier-2 3D maze-chase flag-rally arcade with fuel budgets, smoke screens, pursuing chasers, and Prism Radar.",
        ),
        (
            "prismpipe",
            48u32,
            8u32,
            "PRISM PIPE",
            "Tier-2 3D conduit routing grid with plasma fluid flow, cross-pipe bonuses, preview queue, and Prism Flush.",
        ),
        (
            "prismsweep",
            49u32,
            8u32,
            "PRISM SWEEP",
            "Tier-2 3D hazard-grid minesweeper defusal arcade with flood reveal, flag chords, and Prism Chord.",
        ),
    ] {
        let route = format!("/play/{slug}/");
        let fs_active = flagship.is_some() && target == SiteTarget::Website;
        let body = render_flagship_body(slug, fs_active, resolver);
        let (fcss, script, footer_mode) = if let Some(assets) = flagship
            && target == SiteTarget::Website
        {
            (
                format!(
                    "<link rel=\"stylesheet\" href=\"{}\">\n",
                    html_escape(&resolver.asset("flagship.css"))
                ),
                format!(
                    "<script type=\"module\" src=\"{}\" integrity=\"{}\" crossorigin=\"anonymous\" data-game-id=\"{gid}\" data-grid=\"{grid}\" data-wasm=\"{}\" data-wasm-sri=\"{}\"></script>\n",
                    html_escape(&resolver.asset(&assets.boot_rel)),
                    html_escape(&assets.boot_sri),
                    html_escape(&resolver.asset(&assets.wasm_rel)),
                    html_escape(&assets.wasm_sri),
                ),
                Some("WebGL2 PBR Flagship"),
            )
        } else {
            (String::new(), String::new(), None)
        };
        pages.insert(
            route.clone(),
            page_shell_with_meta(
                ctx,
                &route,
                title,
                desc,
                &body,
                ShellMeta {
                    extra_head: &fcss,
                    extra_script: &script,
                    footer_mode,
                    ..ShellMeta::default()
                },
            ),
        );
    }
}
