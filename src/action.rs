enum SpeedType {
    Bpm,
    Multiplier
}

enum GameSound {
    HitSound,
    Midspin,
}

enum HitSound {
    Hat,
    Kick,
    Shaker,
    Sizzle,
    Chuck,
    ShakerLoud,
    None,
    Hammer,
    KickChroma,
    SnareAcoustic2,
    Sidestick,
    Stick,
    ReverbClack,
    SquareShot,
    PowerDown,
    PowerUp,
    KickHouse,
    KickRupture,
    HatHouse,
    SnareHouse,
    SnareVapor,
    ClapHit,
    ClapHitEcho,
    ReverbClap,
    FireTile,
    IceTile,
    VehiclePositive,
    VehicleNegative
}

enum Easing {
    Linear,
    InSine,
    OutSine,
    InOutSine,
    InQuad,
    OutQuad,
    InOutQuad,
    InCubic,
    OutCubic,
    InOutCubic,
    InQuart,
    OutQuart,
    InOutQuart,
    InQuint,
    OutQuint,
    InOutQuint,
    InExpo,
    OutExpo,
    InOutExpo,
    InCirc,
    OutCirc,
    InOutCirc,
    InElastic,
    OutElastic,
    InOutElastic,
    InBack,
    OutBack,
    InOutBack,
    InBounce,
    OutBounce,
    InOutBounce,
    Flash,
    InFlash,
    OutFlash,
    InOutFlash,
}

enum EasePartBehavior {
    Mirror,
    Repeat,
}

enum AngleCorrectionDir {
    None,
    Forward,
    Backward,
}

enum TargetPlanet {
    Fire,
    Ice,
    Wind,
    All,
}

enum TrackColorType {
    Simple,
    Stripes,
    Glow,
    Blink,
    Switch,
    Rainbow,
    Volume,
}

enum TrackStyle {

}


type Bpm = f64;
type BpmMultiplier = f64;
type TileOffset = i32;
type SoundVolume = u8;
type EventTag = String;
type EventTags = Vec<EventTag>;
type EasingParts = u8;
type Duration = f64;
type DurationSecs = f64;
type CountDownTicks = u8;
type Scale = u16;
type AngleOffset = f64;

struct Color(u8, u8, u8, u8);

enum Event {
    // Gameplay
    SetSpeed { speed_type: SpeedType, beats_per_minute: Bpm, bpm_multiplier: BpmMultiplier, angle_offset: AngleOffset },
    Twirl,
    Checkpoint { tile_offset: TileOffset },
    SetHitsound { game_sound: GameSound, hit_sound: HitSound, volume: SoundVolume },
    PlaySound { hit_sound: HitSound, volume: SoundVolume, angle_offset: AngleOffset, event_tag: EventTags },
    SetPlanetRotation { ease: Easing, ease_parts: EasingParts },
    Pause { duration: Duration, count_down_ticks: CountDownTicks, angle_correction_dir: AngleCorrectionDir },
    AutoPlayTiles { enabled: bool, show_status_text: bool },
    ScalePlanets { duration: Duration, target_planet: TargetPlanet, scale: Scale, angle_offset: AngleOffset, ease: Easing, event_tag: EventTags },

    // Track Events
    ColorTrack { track_color_type: TrackColorType, track_color: Color, secondary_track_color: Color, track_color_anim_duration: Duration,  }
}