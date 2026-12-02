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

> math reduced by 🎲 (it jumped me)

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

## Speedup 4: bits

> hash function by 🎲

use bits instead of indexes, exists operation becomes a reduce

## Speedup 5: bits - in order

> idea by 🎲 (it jumped me)

• o → 000001
• y → 000010
• g → 000100
• b → 001000
• v → 010000
• r → 100000

instead of checking iteratively over an array use leading / trailing zeroes. 

## Speedup X (not implemented)

- early stoping (after batch; not each iteration)
  - check if all bits are here
  - just check if endpoints are here
- paralelisation
  - combine to chunks and work on them in paralel u8 > u128
  - simd
  - threads
- data querks
  - random batch starts
  - even space batch starts