let somme n =
let s = ref 0 in
 for i = 1 to n do
s := !s + i
done;
!s
;;

let time f x =
    let t = Sys.time() in
    let fx = f x in
    Printf.printf "Execution time: %fs\n" (Sys.time() -. t);
    fx
;;

let i = ref 1 in while !i < 1000000000 do
  i := !i * 10;
  let _ = time somme !i in ();
done;;
