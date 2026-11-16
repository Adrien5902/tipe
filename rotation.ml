let table = Array.make 20 Fun.id;;

let rec pgcd a b =
        if b = 0 then
                a
        else
                pgcd b (a mod b)
;;

let rotation_naive t k =
        let n = Array.length table in
        let k = k mod n in
        let i = ref 0 in
        let a = t.(!i) in
        while !i != 0 do
                let j = (!i + k) mod n in
                let tmp = tab.(!i);
                tab.(j) <- tab.(!i);
                tab.(i) <- t
        done
;;

let rotation t k =
        let n = Array.length table in
        let inversion t d f =
                for i = d to f do
                        let temp = t.(i) and j = n - i - 1 in
                        t.(i) <- t.(j);
                        t.(j) <- temp
                done;
        in
        let k = k mod n in
        inversion t 0 (k-1);
        inversion t k (n-1);
        inversion t 0 (n-1);
;;

rotation table 3;;
