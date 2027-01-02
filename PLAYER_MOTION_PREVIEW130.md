# Player first-person motion (preview.130)

Original implementation inspired by the user's requested Punchy-style direction.
The linked Douyin clip was not readable; this is not an exact reproduction or
an asset port. NCLR render_hand v2 supplies the real swing, equip, movement,
velocity, sprint, sneak, use and mining state. The presentation layer adds
bounded smoothly eased offsets to the native arm/item pose; native arm requests
use the player's actual physical hand, skin, width, cuff and light. The engine
rejects duplicate arms, hidden hands, maps and invisibility. The mod does not
cancel vanilla geometry, change the camera, gameplay input, hit timing, damage,
equipment, server-state, or animation assets. Only bare main hand, supported
melee weapons/tools and shields are enhanced; maps, bows, crossbows, food,
tridents and other unsupported items keep vanilla. YSM loaded or another
mod's nonidentity hand transform causes no modifications. Per-hand tracks are
bounded, keyed to player/entity/item/physical side and time, cleared on
unload/disconnect; they reset after a 250 ms gap. Native regression tests cover
mirroring, interpolation at distinct frame rates, transition to rest, equip
fade, finite bounds, identity and unsupported item eligibility. These do not
establish visual acceptance or FPS on iPad. Third-person player limb and combat
pose layers and exact video matching remain future work.
