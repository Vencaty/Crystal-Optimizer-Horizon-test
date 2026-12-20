fn crystal_optimizer_remove(game: &mut Game<'_>, id: i32, sent: bool) {
    if !sent {
        return;
    }
    game.crystals.retain(|c| c.id != id as u32);
}
