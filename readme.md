# T-Rust
This is a CLI Game with the name T-Rust which can be interpreted in multiple ways, such as Treasure Rust, which is the game's theme, Trust, since you have to trust in your gaming skills to beat this game, or simply, T-Rust, as in the letter T, but no matter what you interpret the name as, Rust is always involved.

# Self Hosting
1 - **Fork the repository (duh)**<br>
2 - **In your terminal write ```git clone https://github.com/MustafaBioS/t-rust.git```**<br>
3 - **in the directory where you cloned the project, ```cd t-rust```**<br>
4 - **```cargo run```**

# How to play
Use a true-color terminal at least 48 columns wide and 20 rows tall. Resize it while playing to see more terrain. At 144 × 43 you can see a full chunk at 8 × 8 pixels per tile. Choose **1** for a random map or **3** to enter a numeric seed. Try seed `10` and see if you can open all three chests in two jumps.

You’re the explorer in red. Jump before moving uphill, then let gravity bring you down. When `[E OPEN]` appears, you can loot a chest on your tile or one tile away, including diagonally. Each chest pays out once. Share the seed to challenge a friend on the same terrain with the same gold.

## Expedition
Explore as far left or right as you like in **Moonrise**, **Aurora**, and **Dawn**. The camera follows you. `X` shows your distance from the start, negative to the left and positive to the right. The seed fixes the terrain and loot in both directions, even when you backtrack.

Open any three chests per stage. Jump into floating blue gems for 25 gold each. Gems are optional on Moonrise. Aurora requires at least one and Dawn requires two. Your pack holds three chests and three gems per stage. Once a category is full, its pickups disappear. Collect bonus gems before meeting both goals.

Press Enter after clearing a stage to bank its gold and continue. Retrying resets only the current stage, so you can try a better route without losing gold from earlier stages.

# Keybinds
> **A / Left Arrow** -> Move Backwards<br>
> **D / Right Arrow** -> Move Forward<br>
> **Space / Up Arrow** -> Jump<br>
> **E** -> Open a nearby chest<br>
> **ESC / P** -> Pause or resume<br>
> **Enter** -> Advance after clearing a stage<br>
> **R** -> Restart the current stage<br>
> **N** -> Start a new expedition after clearing a stage<br>
> **Q** -> Quit<br>

# Extra Information
First ever Rust project made by me and @Nullskulls, we used this project as an opportunity for us to learn Rust while also making a fun project which is the game we made in the CLI!<br>
