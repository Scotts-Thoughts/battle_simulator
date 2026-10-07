**Some of your losses weren't real, and that is fixed.** About half of the losses against
Pikachu ("residual damage vs Pikachu") never happened in the game. When Leftovers healed Gloom from
just under 256 HP to 256 or more, the simulator caught the game in the middle of updating the HP
and read it as 0 for an instant. It counted that as Gloom fainting and ended the battle. That
can't happen any more. Run the same test again and those losses should become wins, so your win
rate will go up. In my check of 8 battles, two such losses became wins and nothing else changed.

**About Curse on waking.** In this game, the move Gloom picks while asleep is the one it uses on
the turn it wakes up. Each time it used Curse on waking, your plan still had Curse to do:
- Against Pikachu, "Curse until attack is +6" isn't finished, because Pikachu's Charm keeps
  lowering Gloom's attack. Gloom only moves on to Sludge Bomb once attack reaches +6.
- Against Venusaur, Curse is the stalling step until Sunny Day and the sun are gone.

If you'd rather attack once Gloom wakes up against Pikachu, tell me how you want it to decide.
For example, "Curse to +6 only until the first Rest", or "Sludge Bomb when attack is at least
+2".
