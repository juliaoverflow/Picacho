# src/display/announce.rs: lo que se dice a los lectores de pantalla sin
# mover el foco (regiones activas).

announce-account-problem = { $account }: no se pudo completar «{ $task }». { $details }

announce-downloading = Descargando mensajes: { $done } de { $total }

announce-listing-mail = Listando el correo: { $listed } de { $total }

announce-listed-mail = { $count ->
        [one] Se listó { $shown } mensaje
       *[other] Se listaron los { $shown } mensajes
    }

announce-checked-for-mail = Se terminó de comprobar el correo
