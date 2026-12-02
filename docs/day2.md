# Day2

## Speedup 1: Perfect Hash function

> fn implementation by 🎲

function `(b.wrapping_mul(7).wrapping_add(82) >> 5)`

• 'b' (98) → 0
• 'g' (103) → 1
• 'o' (111) → 2
• 'r' (114) → 3
• 'v' (118) → 4
• 'y' (121) → 5

## Speedup 2: Addition instead of simulation

transition from a -> b: 6
transition stepdown: 5*5 = 25
cost missing: 6

![alt text](attachments/image.png)

## Speedup 3: counting is not needed

> math reduced by 🎲

n: programm len
k: tape len

if n > k each (n - k) must be a duplicate -> 6

repeats:      6(n − k)
transitions:  6(k − 1) − sum_of_gaps
initial:      6

combined:     6(n − k) + 6(k − 1) − sum_of_gaps + 6 
            = 6n − sum_of_gaps

sum_of_gaps = last − first
total = 6n − (last − first)