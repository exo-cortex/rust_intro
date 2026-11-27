
Kleine Code Beispiele zum durchlesen.

Das beispiel "trait definitions" compiliert nicht, da sich der borrow-checker beschwert - Warum ist die Variable "state1" obsolet? 
Vielleicht könnt ihr es fixen? (es gibt verschiedene möglichkeiten).

Für primitive types sind die traits "Copy" und "Clone" schon implementiert. 
Aber wenn wir eigene types definieren müssen wir das a) selbst implementieren, oder b) ein "#derive(Copy)" benutzen (bzw "Clone").

Das Macro beispiel hab ich mir generieren lassen. Das ist auch ein bisschen für mich selbst zum auffrischen :-D. 

