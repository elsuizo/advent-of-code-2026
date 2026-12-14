# Dia2
## Part1

El tren para en la primera estacion; que es una granja grande rodeada de campo

Vemos que los elfos estan viendo como funciona un robot, de una conversacion que
tenemos con ellos nos dicen que el trabajo del robot es seguir una serie de
waypoints de colores mientras van fertilizando, regando y sembrando. Lo que
estan tratando de encontrar los elfos es cuan lejos pueden ir con el programa
actual el robot. Los waypoints se presentan en un patron repetido de seis colores:
red(r), orange(o), yellow(y), green(g), blue(b) y violet(v)
Los primeros waypoints se ven mas o menos asi:

```text
roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
```
El robot tiene un programa(el input) el cual le dice a cual color ir para la
proxima visita. El robot siempre va a el proximo waypoint del color indicado.
Entonces si el robot esta en el waypoint de color rojo, una instruccion de `o`
va a hacer que que viaje una distancia de 1(porque es el waypoint que esta
precisamente al lado) mientras que una instruccion de `r` va a hacer que viaje
una distancia de 6, ya que hay esa cantidad de lugares hasta el proximo `r`

Supongamos que el robot tiene un programa de `obbvb` despues de estas
instrucciones el robot ha recorrido una distancia total de 16(1 + 3 + 6 + 1 + 5)

Algunos ejemplos mas:

 - Un robot con un programa `roygbv` recorre 11
 - Un robot con un programa `vbgyor` recorre 30
 - Un robot con un programa `vvvvvv` recorre 35
