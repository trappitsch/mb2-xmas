# mb2-xmas

This is a very simple Christmas ornament
That will display "Merry Chrismas"
in English, Spanish, German, and French
by scrolling text over the Microbit's buit-in LED display.

The right button (button B) starts the message.
It will go around those four languages forever
or until the left button is pressed.

The left button (button A) stops displaying the messages
after the currently displaying language is done.

All messages scroll with a speed of approximately
13 characters (i.e., Feliz Navidad) per 10 seconds.

This ornament makes heavy use of the
[microbit-bsp](https://github.com/lulf/microbit-bsp)
by simply adopting the `display` example.
