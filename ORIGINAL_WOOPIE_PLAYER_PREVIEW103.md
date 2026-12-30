# Original Woopie player abilities

GPL-3.0-only source: https://github.com/PlaIsMe/AnnoyingLib/blob/d9aadbfe012bc4f3387ffe63e817ea42ec28b598/src/main/java/com/pla/annoyingvillagers/item/WoopieTheSwordItem.java (blob 725f41bc264be9d771acc572de8f18ee98cc0cd3).

Main-hand right click: native swing, 1 durability in non-creative, 600 ticks cooldown, source tick 5 actual view target within 5 blocks, 2.1x current attack damage, tick 10 true radius-2 explosion without fire or block destruction. Native exposure and knockback; source wind positioning from approximate held-sword anchor.

Sneak-right-click maps source vanilla special without adding a key: 300 ticks cooldown, immediate wind burst at held-sword anchor; source look target within 12 blocks or facing; horizontal 2.2 blocks/tick for ticks 1-6, preserving vertical velocity and using the native player motion packet. Ticks 1-8 damage real living targets in player's expanded AABB (+1.35 XZ/+0.75 Y) once per UUID per cast. Existing team/creative/spectator safety, capped 16 active casts / 64 contacts, equipped stack and selected slot revalidation, player alive, level/UUID, no mounted rush, reset on server stop/start.

Existing combat stance manual and off-hand blocking remain; no new ID, resource or key. Native gust replaces unsupported Effekseer original, using existing Woopie wind sound, native swing instead of Better Combat animation. This restores the original player's non-rig skills, not the separate NPC flying/extra ultimate rig yet. Native tests cover routing, frame timing, geometry, and settings; in-game iOS motion and blast behavior still need validation.
