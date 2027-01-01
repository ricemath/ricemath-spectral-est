# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### Complex::new

**In plain words:** Gives you a paired number for wave calculations, with a real part and an imaginary part. Use it when preparing wave data whose parts are already known; it stores each part as supplied.

### DampedRandomWalk::from_sf_infinity

**In plain words:** Gives you a model of random changes that settle back toward an average, using the typical difference between readings far apart in time. Use it to prepare a model of a record of changing brightness.

### DampedRandomWalk::from_driving_amplitude

**In plain words:** Gives you a model of random changes from the strength of the disturbances and how long their effects last. Use it when a brightness study describes what drives the changes rather than their spread over a long time.

### Welch::new

**In plain words:** Gives you a starting point for finding how signal power is spread across slow and fast changes. Use it when readings arrive over time or a recording is too large to load at once.

### Welch::finish

**In plain words:** Gives you the average signal power at each frequency and the count of complete sections used. Use it after adding the readings from a recording; an unfinished last section is left out.

### Welch::push

**In plain words:** Adds the next readings to a running estimate of how signal power is spread across frequencies. Use it as each piece of a recording arrives, keeping the readings in time order.
