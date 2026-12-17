// offset dumper: https://git.imtheo.lol/theo/RbxDumperV2

pub const ROBLOX_VERSION: &'static str = "version-f0ea5da9412f4e35";

pub mod AIRPROPERTIES {
    		pub const AIRDENSITY: usize = 0x18;
    		pub const GLOBALWIND: usize = 0x3c;
}

pub mod ANIMATIONTRACK {
    		pub const ANIMATION: usize = 0xa0;
    		pub const ANIMATOR: usize = 0xf8;
    		pub const ISPLAYING: usize = 0xa10;
    		pub const LOOPED: usize = 0xcd;
    		pub const SPEED: usize = 0xbc;
    		pub const TIMEPOSITION: usize = 0xc0;
}

pub mod ANIMATOR {
    		pub const ACTIVEANIMATIONS: usize = 0x900;
}

pub mod ATMOSPHERE {
    		pub const COLOR: usize = 0xa0;
    		pub const DECAY: usize = 0xac;
    		pub const DENSITY: usize = 0xb8;
    		pub const GLARE: usize = 0xbc;
    		pub const HAZE: usize = 0xc0;
    		pub const OFFSET: usize = 0xc4;
}

pub mod ATTACHMENT {
    		pub const POSITION: usize = 0xac;
}

pub mod BASEPART {
    		pub const CASTSHADOW: usize = 0x120;
    		pub const COLOR3: usize = 0x11c;
    		pub const LOCKED: usize = 0x121;
    		pub const MASSLESS: usize = 0x122;
    		pub const PRIMITIVE: usize = 0x178;
    		pub const REFLECTANCE: usize = 0xf4;
    		pub const SHAPE: usize = 0x1a0;
    		pub const TRANSPARENCY: usize = 0x118;
}

pub mod BEAM {
    		pub const ATTACHMENT0: usize = 0x148;
    		pub const ATTACHMENT1: usize = 0x158;
    		pub const BRIGHTNESS: usize = 0x168;
    		pub const CURVESIZE0: usize = 0x16c;
    		pub const CURVESIZE1: usize = 0x170;
    		pub const LIGHTEMISSION: usize = 0x174;
    		pub const LIGHTINFLUENCE: usize = 0x178;
    		pub const TEXTURE: usize = 0x128;
    		pub const TEXTURELENGTH: usize = 0x184;
    		pub const TEXTURESPEED: usize = 0x18c;
    		pub const WIDTH0: usize = 0x190;
    		pub const WIDTH1: usize = 0x194;
    		pub const ZOFFSET: usize = 0x198;
}

pub mod BLOOMEFFECT {
    		pub const ENABLED: usize = 0x98;
    		pub const INTENSITY: usize = 0xa0;
    		pub const SIZE: usize = 0xa4;
    		pub const THRESHOLD: usize = 0xa8;
}

pub mod BLUREFFECT {
    		pub const ENABLED: usize = 0x98;
    		pub const SIZE: usize = 0xa0;
}

pub mod BYTECODE {
    		pub const POINTER: usize = 0x18;
    		pub const SIZE: usize = 0x28;
}

pub mod CACHEDITEM {
    		pub const FILEMESHDATA: usize = 0x40;
}

pub mod CAMERA {
    		pub const CAMERASUBJECT: usize = 0xb0;
    		pub const CAMERATYPE: usize = 0x120;
    		pub const FIELDOFVIEW: usize = 0x128;
    		pub const IMAGEPLANEDEPTH: usize = 0x2d4;
    		pub const POSITION: usize = 0xe4;
    		pub const ROTATION: usize = 0xc0;
    		pub const VIEWPORT: usize = 0x284;
    		pub const VIEWPORTSIZE: usize = 0x2c4;
}

pub mod CHARACTERMESH {
    		pub const BASETEXTUREID: usize = 0xb0;
    		pub const BODYPART: usize = 0x130;
    		pub const MESHID: usize = 0xe0;
    		pub const OVERLAYTEXTUREID: usize = 0x110;
}

pub mod CLICKDETECTOR {
    		pub const MAXACTIVATIONDISTANCE: usize = 0xd0;
    		pub const MOUSEICON: usize = 0xb0;
}

pub mod CLOTHING {
    		pub const COLOR3: usize = 0x108;
    		pub const TEMPLATE: usize = 0xe8;
}

pub mod COLORCORRECTIONEFFECT {
    		pub const BRIGHTNESS: usize = 0xac;
    		pub const CONTRAST: usize = 0xb0;
    		pub const ENABLED: usize = 0x98;
    		pub const TINTCOLOR: usize = 0xa0;
}

pub mod COLORGRADINGEFFECT {
    		pub const ENABLED: usize = 0x98;
    		pub const TONEMAPPERPRESET: usize = 0xa0;
}

pub mod DATAMODEL {
    		pub const CREATORID: usize = 0x170;
    		pub const GAMEID: usize = 0x178;
    		pub const GAMELOADED: usize = 0x588;
    		pub const JOBID: usize = 0x108;
    		pub const PLACEID: usize = 0x180;
    		pub const PLACEVERSION: usize = 0x19c;
    		pub const PRIMITIVECOUNT: usize = 0x410;
    		pub const SCRIPTCONTEXT: usize = 0x440;
    		pub const SERVERIP: usize = 0x570;
    		pub const TORENDERVIEW1: usize = 0x1b8;
    		pub const TORENDERVIEW2: usize = 0x8;
    		pub const TORENDERVIEW3: usize = 0x28;
    		pub const WORKSPACE: usize = 0x148;
}

pub mod DEPTHOFFIELDEFFECT {
    		pub const ENABLED: usize = 0x98;
    		pub const FARINTENSITY: usize = 0xa0;
    		pub const FOCUSDISTANCE: usize = 0xa4;
    		pub const INFOCUSRADIUS: usize = 0xa8;
    		pub const NEARINTENSITY: usize = 0xac;
}

pub mod DRAGDETECTOR {
    		pub const ACTIVATEDCURSORICON: usize = 0x188;
    		pub const CURSORICON: usize = 0xb0;
    		pub const MAXACTIVATIONDISTANCE: usize = 0xd0;
    		pub const MAXDRAGANGLE: usize = 0x270;
    		pub const MAXDRAGTRANSLATION: usize = 0x234;
    		pub const MAXFORCE: usize = 0x274;
    		pub const MAXTORQUE: usize = 0x278;
    		pub const MINDRAGANGLE: usize = 0x27c;
    		pub const MINDRAGTRANSLATION: usize = 0x240;
    		pub const REFERENCEINSTANCE: usize = 0x1b8;
    		pub const RESPONSIVENESS: usize = 0x288;
}

pub mod FAKEDATAMODEL {
    		pub const POINTER: usize = 0x8eb6960;
    		pub const REALDATAMODEL: usize = 0x1f8;
}

pub mod FILEMESHDATA {
    		pub const AABBMAX: usize = 0x18c;
    		pub const AABBMIN: usize = 0x180;
    		pub const FACES: usize = 0x30;
    		pub const FACESEND: usize = 0x38;
    		pub const VERTICES: usize = 0x0;
    		pub const VERTICESEND: usize = 0x8;
}

pub mod GUIBASE2D {
    		pub const ABSOLUTEPOSITION: usize = 0xf4;
    		pub const ABSOLUTEROTATION: usize = 0xd0;
    		pub const ABSOLUTESIZE: usize = 0xfc;
}

pub mod GUIOBJECT {
    		pub const BACKGROUNDCOLOR3: usize = 0x508;
    		pub const BACKGROUNDTRANSPARENCY: usize = 0x514;
    		pub const BORDERCOLOR3: usize = 0x514;
    		pub const IMAGE: usize = 0x9a8;
    		pub const LAYOUTORDER: usize = 0x544;
    		pub const POSITION: usize = 0x4d8;
    		pub const RICHTEXT: usize = 0xba0;
    		pub const ROTATION: usize = 0xd0;
    		pub const SCREENGUI_ENABLED: usize = 0x490;
    		pub const SIZE: usize = 0x4f8;
    		pub const TEXT: usize = 0xe08;
    		pub const TEXTCOLOR3: usize = 0xeb8;
    		pub const VISIBLE: usize = 0x575;
    		pub const ZINDEX: usize = 0x56c;
}

pub mod HUMANOID {
    		pub const AUTOJUMPENABLED: usize = 0x1c8;
    		pub const AUTOROTATE: usize = 0x1c9;
    		pub const AUTOMATICSCALINGENABLED: usize = 0x1ca;
    		pub const BREAKJOINTSONDEATH: usize = 0x1cc;
    		pub const CAMERAOFFSET: usize = 0x110;
    		pub const DISPLAYDISTANCETYPE: usize = 0x174;
    		pub const DISPLAYNAME: usize = 0xa0;
    		pub const EVALUATESTATEMACHINE: usize = 0x1cd;
    		pub const FLOORMATERIAL: usize = 0x178;
    		pub const HEALTH: usize = 0x184;
    		pub const HEALTHDISPLAYDISTANCE: usize = 0x17c;
    		pub const HEALTHDISPLAYTYPE: usize = 0x180;
    		pub const HIPHEIGHT: usize = 0x0;
    		pub const HUMANOIDROOTPART: usize = 0x460;
    		pub const HUMANOIDSTATE: usize = 0x8a8;
    		pub const HUMANOIDSTATEID: usize = 0x20;
    		pub const ISWALKING: usize = 0xa2e;
    		pub const JUMP: usize = 0x1d0;
    		pub const JUMPHEIGHT: usize = 0x194;
    		pub const JUMPPOWER: usize = 0x198;
    		pub const MAXHEALTH: usize = 0x19c;
    		pub const MAXSLOPEANGLE: usize = 0x1a0;
    		pub const MOVEDIRECTION: usize = 0x134;
    		pub const MOVETOPART: usize = 0x100;
    		pub const MOVETOPOINT: usize = 0x158;
    		pub const NAMEDISPLAYDISTANCE: usize = 0x1a4;
    		pub const NAMEOCCLUSION: usize = 0x1a8;
    		pub const PLATFORMSTAND: usize = 0x1d2;
    		pub const REQUIRESNECK: usize = 0x1d3;
    		pub const RIGTYPE: usize = 0x1b4;
    		pub const SEATPART: usize = 0xf0;
    		pub const SIT: usize = 0x1d3;
    		pub const TARGETPOINT: usize = 0x140;
    		pub const USEJUMPPOWER: usize = 0x1d6;
    		pub const WALKTIMER: usize = 0x0;
    		pub const WALKSPEED: usize = 0x1c4;
    		pub const WALKSPEEDCHECK: usize = 0x39c;
}

pub mod INSTANCE {
    		pub const CHILDRENEND: usize = 0x8;
    		pub const CHILDRENSTART: usize = 0x70;
    		pub const CLASSBASE: usize = 0x1b0;
    		pub const CLASSDESCRIPTOR: usize = 0x18;
    		pub const CLASSNAME: usize = 0x8;
    		pub const NAME: usize = 0x0;
    		pub const NAMECONTAINER: usize = 0x68;
    		pub const PARENT: usize = 0x60;
    		pub const THIS: usize = 0x8;
}

pub mod LRUHOLDER {
    		pub const MEMENFORCEDLRUCACHE: usize = 0x20;
}

pub mod LRUNODE {
    		pub const ASSETID: usize = 0x10;
    		pub const CACHEDITEM: usize = 0x40;
    		pub const NEXT: usize = 0x0;
}

pub mod LIGHTING {
    		pub const AMBIENT: usize = 0xb8;
    		pub const BRIGHTNESS: usize = 0x100;
    		pub const CLOCKTIME: usize = 0xb0;
    		pub const COLORSHIFT_BOTTOM: usize = 0xd0;
    		pub const COLORSHIFT_TOP: usize = 0xc4;
    		pub const ENVIRONMENTDIFFUSESCALE: usize = 0x104;
    		pub const ENVIRONMENTSPECULARSCALE: usize = 0x108;
    		pub const EXPOSURECOMPENSATION: usize = 0x10c;
    		pub const FOGCOLOR: usize = 0xdc;
    		pub const FOGEND: usize = 0x114;
    		pub const FOGSTART: usize = 0x118;
    		pub const GEOGRAPHICLATITUDE: usize = 0x11c;
    		pub const GLOBALSHADOWS: usize = 0x12c;
    		pub const GRADIENTBOTTOM: usize = 0x178;
    		pub const GRADIENTTOP: usize = 0x138;
    		pub const LIGHTCOLOR: usize = 0x144;
    		pub const LIGHTDIRECTION: usize = 0x150;
    		pub const MOONPOSITION: usize = 0x16c;
    		pub const OUTDOORAMBIENT: usize = 0xe8;
    		pub const SKY: usize = 0x1b0;
    		pub const SOURCE: usize = 0x15c;
    		pub const SUNPOSITION: usize = 0x160;
}

pub mod LOCALSCRIPT {
    		pub const BYTECODE: usize = 0x0;
    		pub const GUID: usize = 0xb8;
    		pub const HASH: usize = 0x188;
}

pub mod MATERIALCOLORS {
    		pub const ASPHALT: usize = 0x30;
    		pub const BASALT: usize = 0x27;
    		pub const BRICK: usize = 0xf;
    		pub const COBBLESTONE: usize = 0x33;
    		pub const CONCRETE: usize = 0xc;
    		pub const CRACKEDLAVA: usize = 0x2d;
    		pub const GLACIER: usize = 0x1b;
    		pub const GRASS: usize = 0x6;
    		pub const GROUND: usize = 0x2a;
    		pub const ICE: usize = 0x36;
    		pub const LEAFYGRASS: usize = 0x39;
    		pub const LIMESTONE: usize = 0x3f;
    		pub const MUD: usize = 0x24;
    		pub const PAVEMENT: usize = 0x42;
    		pub const ROCK: usize = 0x18;
    		pub const SALT: usize = 0x3c;
    		pub const SAND: usize = 0x12;
    		pub const SANDSTONE: usize = 0x21;
    		pub const SLATE: usize = 0x9;
    		pub const SNOW: usize = 0x1e;
    		pub const WOODPLANKS: usize = 0x15;
}

pub mod MEMENFORCEDLRUCACHE {
    		pub const HEAD: usize = 0x8;
}

pub mod MESHCONTENTPROVIDER {
    		pub const LRUHOLDER: usize = 0xc0;
}

pub mod MESHPART {
    		pub const MESHID: usize = 0x2f8;
    		pub const MESHSIZE: usize = 0x210;
    		pub const TEXTURE: usize = 0x328;
}

pub mod MISC {
    		pub const ADORNEE: usize = 0xd8;
    		pub const ANIMATIONID: usize = 0xa8;
    		pub const STRINGLENGTH: usize = 0x10;
    		pub const VALUE: usize = 0xa0;
}

pub mod MODEL {
    		pub const PRIMARYPART: usize = 0x240;
    		pub const SCALE: usize = 0x12c;
}

pub mod MODULESCRIPT {
    		pub const BYTECODE: usize = 0x0;
    		pub const GUID: usize = 0xb8;
    		pub const HASH: usize = 0x348;
    		pub const ISCORESCRIPT: usize = 0x0;
}

pub mod MOUSESERVCE {
    		pub const MOUSEPOSITION: usize = 0xbc;
}

pub mod MOUSESERVICE {
    		pub const INPUTOBJECT: usize = 0xe8;
    		pub const INPUTOBJECT2: usize = 0xf8;
    		pub const SENSITIVITYPOINTER: usize = 0x0;
}

pub mod PARTICLEEMITTER {
    		pub const ACCELERATION: usize = 0x1c8;
    		pub const BRIGHTNESS: usize = 0x204;
    		pub const DRAG: usize = 0x208;
    		pub const LIFETIME: usize = 0x1dc;
    		pub const LIGHTEMISSION: usize = 0x220;
    		pub const LIGHTINFLUENCE: usize = 0x224;
    		pub const RATE: usize = 0x230;
    		pub const ROTSPEED: usize = 0x1e4;
    		pub const ROTATION: usize = 0x1ec;
    		pub const SPEED: usize = 0x1f4;
    		pub const SPREADANGLE: usize = 0x1fc;
    		pub const TEXTURE: usize = 0x1a8;
    		pub const TIMESCALE: usize = 0x244;
    		pub const VELOCITYINHERITANCE: usize = 0x248;
    		pub const ZOFFSET: usize = 0x24c;
}

pub mod PLAYER {
    		pub const ACCOUNTAGE: usize = 0x364;
    		pub const CAMERAMODE: usize = 0x378;
    		pub const DISPLAYNAME: usize = 0x120;
    		pub const HEALTHDISPLAYDISTANCE: usize = 0x3a0;
    		pub const LOCALPLAYER: usize = 0x118;
    		pub const LOCALEID: usize = 0x0;
    		pub const MAXZOOMDISTANCE: usize = 0x370;
    		pub const MINZOOMDISTANCE: usize = 0x374;
    		pub const MODELINSTANCE: usize = 0x2a0;
    		pub const MOUSE: usize = 0x11f0;
    		pub const NAMEDISPLAYDISTANCE: usize = 0x3b0;
    		pub const TEAM: usize = 0x2e0;
    		pub const TEAMCOLOR: usize = 0x3b8;
    		pub const USERID: usize = 0xb8;
}

pub mod PLAYERCONFIGURER {
    		pub const POINTER: usize = 0x0;
}

pub mod PLAYERMOUSE {
    		pub const ICON: usize = 0xb0;
    		pub const WORKSPACE: usize = 0x138;
}

pub mod PRIMITIVE {
    		pub const ASSEMBLYANGULARVELOCITY: usize = 0xec;
    		pub const ASSEMBLYLINEARVELOCITY: usize = 0xe0;
    		pub const FLAGS: usize = 0x1be;
    		pub const MATERIAL: usize = 0x0;
    		pub const OWNER: usize = 0x218;
    		pub const POSITION: usize = 0xd4;
    		pub const ROTATION: usize = 0xb0;
    		pub const SIZE: usize = 0x1c4;
    		pub const VALIDATE: usize = 0x6;
}

pub mod PRIMITIVEFLAGS {
    		pub const ANCHORED: usize = 0x2;
    		pub const CANCOLLIDE: usize = 0x8;
    		pub const CANQUERY: usize = 0x20;
    		pub const CANTOUCH: usize = 0x10;
}

pub mod PROXIMITYPROMPT {
    		pub const ACTIONTEXT: usize = 0x98;
    		pub const ENABLED: usize = 0x11e;
    		pub const GAMEPADKEYCODE: usize = 0x104;
    		pub const HOLDDURATION: usize = 0x108;
    		pub const KEYCODE: usize = 0x10c;
    		pub const MAXACTIVATIONDISTANCE: usize = 0x110;
    		pub const OBJECTTEXT: usize = 0xb8;
    		pub const REQUIRESLINEOFSIGHT: usize = 0x11f;
}

pub mod RENDERJOB {
    		pub const FAKEDATAMODEL: usize = 0x38;
    		pub const REALDATAMODEL: usize = 0x1f0;
    		pub const RENDERVIEW: usize = 0x1e0;
}

pub mod RENDERVIEW {
    		pub const DEVICED3D11: usize = 0x0;
    		pub const LIGHTINGVALID: usize = 0x0;
    		pub const SKYVALID: usize = 0x0;
    		pub const VISUALENGINE: usize = 0x0;
}

pub mod RUNSERVICE {
    		pub const HEARTBEATFPS: usize = 0xdc;
    		pub const HEARTBEATTASK: usize = 0x610;
}

pub mod SCRIPT {
    		pub const BYTECODE: usize = 0x0;
    		pub const GUID: usize = 0xb8;
    		pub const HASH: usize = 0x188;
}

pub mod SCRIPTCONTEXT {
    		pub const REQUIREBYPASS: usize = 0x0;
}

pub mod SEAT {
    		pub const OCCUPANT: usize = 0x200;
}

pub mod SKY {
    		pub const MOONANGULARSIZE: usize = 0x22c;
    		pub const MOONTEXTUREID: usize = 0xb0;
    		pub const SKYBOXBK: usize = 0xe0;
    		pub const SKYBOXDN: usize = 0x110;
    		pub const SKYBOXFT: usize = 0x140;
    		pub const SKYBOXLF: usize = 0x170;
    		pub const SKYBOXORIENTATION: usize = 0x220;
    		pub const SKYBOXRT: usize = 0x1a0;
    		pub const SKYBOXUP: usize = 0x1d0;
    		pub const STARCOUNT: usize = 0x230;
    		pub const SUNANGULARSIZE: usize = 0x224;
    		pub const SUNTEXTUREID: usize = 0x200;
}

pub mod SOUND {
    		pub const ISPLAYING: usize = 0x130;
    		pub const LOOPED: usize = 0x12d;
    		pub const PLAYBACKSPEED: usize = 0x10c;
    		pub const ROLLOFFMAXDISTANCE: usize = 0x110;
    		pub const ROLLOFFMINDISTANCE: usize = 0x114;
    		pub const SOUNDGROUP: usize = 0xd0;
    		pub const SOUNDID: usize = 0xb0;
    		pub const VOLUME: usize = 0x120;
}

pub mod SPAWNLOCATION {
    		pub const ALLOWTEAMCHANGEONTOUCH: usize = 0x1d8;
    		pub const ENABLED: usize = 0x1d9;
    		pub const FORCEFIELDDURATION: usize = 0x1d0;
    		pub const NEUTRAL: usize = 0x1da;
    		pub const TEAMCOLOR: usize = 0x1d4;
}

pub mod SPECIALMESH {
    		pub const MESHID: usize = 0xe0;
    		pub const SCALE: usize = 0xac;
}

pub mod STATSITEM {
    		pub const VALUE: usize = 0x98;
}

pub mod SUNRAYSEFFECT {
    		pub const ENABLED: usize = 0x98;
    		pub const INTENSITY: usize = 0xa0;
    		pub const SPREAD: usize = 0xa4;
}

pub mod SURFACEAPPEARANCE {
    		pub const ALPHAMODE: usize = 0x1d8;
    		pub const COLOR: usize = 0x1c0;
    		pub const COLORMAP: usize = 0xb0;
    		pub const EMISSIVEMASKCONTENT: usize = 0xe0;
    		pub const EMISSIVESTRENGTH: usize = 0x1dc;
    		pub const EMISSIVETINT: usize = 0x1cc;
    		pub const METALNESSMAP: usize = 0x110;
    		pub const NORMALMAP: usize = 0x140;
    		pub const ROUGHNESSMAP: usize = 0x170;
}

pub mod TASKSCHEDULER {
    		pub const JOBEND: usize = 0xd0;
    		pub const JOBNAME: usize = 0x18;
    		pub const JOBSTART: usize = 0xc8;
    		pub const MAXFPS: usize = 0x1000;
    		pub const POINTER: usize = 0x8e4d7b8;
}

pub mod TEAM {
    		pub const BRICKCOLOR: usize = 0xa0;
}

pub mod TERRAIN {
    		pub const GRASSLENGTH: usize = 0x1d8;
    		pub const MATERIALCOLORS: usize = 0x4a0;
    		pub const WATERCOLOR: usize = 0x1c8;
    		pub const WATERREFLECTANCE: usize = 0x1e0;
    		pub const WATERTRANSPARENCY: usize = 0x1e4;
    		pub const WATERWAVESIZE: usize = 0x1e8;
    		pub const WATERWAVESPEED: usize = 0x1ec;
}

pub mod TEXTURES {
    		pub const DECAL_TEXTURE: usize = 0x1c8;
    		pub const TEXTURE_TEXTURE: usize = 0x1c8;
}

pub mod TOOL {
    		pub const CANBEDROPPED: usize = 0x4a0;
    		pub const ENABLED: usize = 0x4a1;
    		pub const GRIP: usize = 0x494;
    		pub const MANUALACTIVATIONONLY: usize = 0x4a2;
    		pub const REQUIRESHANDLE: usize = 0x4a3;
    		pub const TEXTUREID: usize = 0x348;
    		pub const TOOLTIP: usize = 0x450;
}

pub mod UNIONOPERATION {
    		pub const ASSETID: usize = 0x2f8;
}

pub mod USERINPUTSERVICE {
    		pub const WINDOWINPUTSTATE: usize = 0x288;
}

pub mod VEHICLESEAT {
    		pub const MAXSPEED: usize = 0x210;
    		pub const STEERFLOAT: usize = 0x214;
    		pub const THROTTLEFLOAT: usize = 0x218;
    		pub const TORQUE: usize = 0x21c;
    		pub const TURNSPEED: usize = 0x220;
}

pub mod VISUALENGINE {
    		pub const DIMENSIONS: usize = 0xb10;
    		pub const FAKEDATAMODEL: usize = 0xaf0;
    		pub const POINTER: usize = 0x8942e38;
    		pub const RENDERVIEW: usize = 0xc50;
    		pub const VIEWMATRIX: usize = 0x1b0;
}

pub mod WELD {
    		pub const PART0: usize = 0x100;
    		pub const PART1: usize = 0x110;
}

pub mod WELDCONSTRAINT {
    		pub const PART0: usize = 0xa0;
    		pub const PART1: usize = 0xb0;
}

pub mod WINDOWINPUTSTATE {
    		pub const CAPSLOCK: usize = 0x40;
    		pub const CURRENTTEXTBOX: usize = 0x48;
}

pub mod WORKSPACE {
    		pub const CURRENTCAMERA: usize = 0x4a0;
    		pub const DISTRIBUTEDGAMETIME: usize = 0x4c0;
    		pub const READONLYGRAVITY: usize = 0x9d0;
    		pub const WORLD: usize = 0x3f8;
}

pub mod WORLD {
    		pub const AIRPROPERTIES: usize = 0x230;
    		pub const FALLENPARTSDESTROYHEIGHT: usize = 0x20c;
    		pub const GRAVITY: usize = 0x218;
    		pub const PRIMITIVES: usize = 0x2a0;
    		pub const WORLDSTEPSPERSEC: usize = 0x868;
}