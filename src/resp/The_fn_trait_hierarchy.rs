/*
 ? La Jerarquia de los traits
 * El trait fm es actualmente uno de 3 traits que indican tipo llamable, un procedimiento invoable. Rust usa la terminologia de llamada al operador para describir estos traits. Por lo tanto, el operador de llamada signifca que esos tipos implementan esos traits indicando que ellos pueden ser invocados con el operador de llamada que son el par de parentesis. Estos 3 traits son:
 * 
 * 1.- Fn Once
 * 2.- Fn Mut
 * 3.- Fn
 * 
 * El primer detalle que hay que recordar es que estos 3 traits forman una jerarquia, una jerarquia de traits y subtraits.
 * FnMut es un subtrait de FnOnce y Fn es un subtrait de FnMut, en otras palabras, FnOnce esta hasta arriba y Fn hasta abajo.
 * 
 * FnOnce
 *   /\
 *   | 
 *   | 
 * FnMute
 *   /\
 *   | 
 *   | 
 *  Fn
 * 
 * En un paradigma funcional, las closures pueden ser enviadas como parametro, para ello debemos indicar el tipo de dato, que en Rust vendra dado por la implementacion de estos traits.
 * Si declaramos un parametro que acepte una closure que implemente el trait FnOnce, tambien aceptara aquellos valores que implementen los traits FnMute y Fn, lo que significa que sera sumatorio, indica que cumple los requerimeintos de los demas traits.
 * 
 * Si un tipo implementa el trait FnMute, solo aceptara valores de FnMute y Fn, si insertamos un valor FnOnce marcara error.
 * Si un tipo implementa el trait Fn, solo aceptara valores de Fn, si insertamos un valor FnOnce o FnMute marcara error.
 * 
 * Estos traits tienen diferencias entre si.
 * Cada uno de ellos responde de diferente manera al ownership. 
 * FnOnce -> Captura valores por transferencia de ownership, este tipo de closure solo se invocara una vez.
 * FnMute -> Captura valores por referencia mutable, este tipo de closure puede ser invocada muchas veces.
 * Fn -> Captura valores por referencias inmutables (de solo lectura) o no captura nada del todo, este tipo de closure puede ser invocada muchas veces.
 */

fn main() {}
