# Nonsible

```text
            __                    _  _      _
         /\ \ \ ___   _ __   ___ (_)| |__  | |  ___
 _____  /  \/ // _ \ | '_ \ / __|| || '_ \ | | / _ \ _____
|_____|/ /\  /| (_) || | | |\__ \| || |_) || ||  __/|_____|
       \_\ \/  \___/ |_| |_||___/|_||_.__/ |_| \___|
```

[Quick start](#quick-start) · [Inicio rápido](#inicio-rápido)

## Quick start

1. Download the file for the computer running Nonsible from the [latest release](https://github.com/nonsible/nonsible/releases/latest).

   | Local platform | File |
   | --- | --- |
   | Linux x64 | `nonsible` |
   | macOS Apple Silicon | `nonsible-macos-arm64` |
   | macOS Intel | `nonsible-macos-x86_64` |
   | Windows x64 | `nonsible-windows-x86_64.exe` |

   On Linux and macOS, rename the download to `nonsible`, run `chmod +x nonsible`, and check it with `./nonsible --help`.
   On Windows, rename it to `nonsible.exe` and run `.\nonsible.exe --help` in PowerShell.

2. Make sure the OpenSSH client provides `ssh` on your local PATH (`scp` is also needed for file-copy tasks).
   Use a reachable Linux machine with an SSH server, a readable `/etc/os-release`, and a user authorized to connect with your SSH key.
   In the command below, replace the example IP and user with yours. Load your key into the SSH agent if needed.

   ```bash
   ssh demo@192.0.2.10 'cat /etc/os-release'
   ```

   On the first connection, confirm the host key only after checking its fingerprint with the server administrator or console.
   OpenSSH saves the key in `known_hosts`, which Nonsible requires for strict host key checking.

3. In the directory with the binary, create `hosts.yml` and `tasks.yml`. Use the same user and IP as in the SSH check.

   `hosts.yml`

   ```yaml
   - name: demo
     username: demo
     ip: 192.0.2.10
     sudo: false
   ```

   `tasks.yml`

   ```yaml
   - name: Check hostname
     task: Run
     command: hostname
   ```

4. Run `./nonsible hosts.yml tasks.yml` on Linux or macOS, or `.\nonsible.exe hosts.yml tasks.yml` in PowerShell.
   Nonsible reports that `Check hostname` succeeded on `demo`. The command runs without sudo and does not change the server.

## English

Nonsible is an alternative to Ansible. It is open source and developed in **Rust**. The idea is not to depend on factors like Python, as it commits us to having Python installed on all of our machines, among other requirements.

On several occasions, I have encountered the problem that I couldn't install _pip_, and I had to resort to using _pip3_ or even _python3 -m_. This seems very unintuitive to me; every time I install Ansible, I have to do a different workaround.

## Nonsible pros

1. It's cross-platform.
   The project is developed in **Rust**, which allows creating a build independently of the operating system you are working on.

2. Perfect for small tasks.
   This project works very well for installing a package on multiple machines or updating all systems in our company.

3. It's scalable.
   We can organize the **connections** and **tasks** in **2 YAML files**. This allows us to have multiple YAML files depending on the task we want to perform on the machines we want to perform it on. It all depends on how you want to organize yourself!

4. Adapts to your needs.
   Nonsible can be used in various ways. With a _fully interactive interface_, a _semi-interactive interface_, or in a _completely unattended manner_.

## Usage Types

Usage types are _completely interactive_, _semi-interactive_, and _unattended_.

- **Interactive** (Without any arguments): In the interactive way, we need to manually add the connections, although we can open a YAML file of tasks. When a declarative task run starts, Nonsible tests the loaded connections first. This way of running Nonsible is very useful when the task you need to perform is simple or occasional.

- **Semi-Interactive** (With one argument): The argument we add will be a YAML file of targets (connections). The idea is to load multiple connections, as it can be the most tedious task to perform, and from there, we can install either imperatively or declaratively.
  It's interesting because we can see in the table the added connections and their details, ideal for checking if all the data is as desired.

- **Unattended** (With two or more arguments): It is the perfect methodology for creating automation in a CI/CD pipeline. The first argument would be a YAML file of targets (connections), and the second would be the YAML file of tasks.
  This mode reads `/etc/os-release`, detects the remote OS family, tests the loaded connections first, expands any `Include` entries while parsing the task YAML, and then runs the resulting tasks step by step.

## YAML examples

- Target YAML: In this YAML we are going to write our connections data as an array.

```yaml
# Without label
- name: ne
  username: nedd
  ip: 1.2.4.8
  sudo: true
  pem: ./pem/pemname2.pem

# With label
- name: illo
  username: hola
  ip: 8.4.2.1
  sudo: true
  pem: ./pem/pemname1.pem
  labels:
    - tree
```

- Tasks YAML: In this YAML we define the tasks as an array. The `package` field accepts one package or several whitespace-separated tokens, so you can pass package names and flags together.

```yaml
# Install a package, introducing it's name
- name: Install tree
  task: Install
  package: tree

# Uninstall a package, introducing it's name
- name: Uninstall tree
  task: Uninstall
  package: tree

# Simply runs a command
- name: Simply run 1
  task: Run
  command: apt install tree -y

# Update all the system dependencies
- name: UpdateAll
  task: UpdateAll
  package:

# Upgrade all the system dependencies
- name: UpgradeAll
  task: UpgradeAll
  package:

# Any of the previous tasks can be labeled as you want
- name: Update with label
  task: UpdateAll
  package:
  matchLabels:
    - testing

- name: Upgrade with label
  task: UpgradeAll
  package:
  matchLabels:
    - testing

- name: Install tree with label
  task: Install
  package: tree
  matchLabels:
    - prueba
    - testing

- name: Uninstall tree with label
  task: Uninstall
  package: tree
  matchLabels:
    - testing
```

## Labels and matchlabels
If you set a matchlabel to a task, the task only will be executed by a connection that has the same label.
This allow you to filtering the execution of tasks.

## Additional arguments
- --help or -h: Print inline help.
- --force: Runs Nonsible even if a connection is failed. The failed connection's tasks wont be executed.
- --continueonerror: Runs Nonsible even if a connection is failed, and executes every task on failed connections too.
- --no-color: Disable ANSI colors in the output.
- --debug-output: Print stdout/stderr summaries when a remote command fails.

## Implementation notes
- Task YAML is parsed with typed task names and stricter validation.
- Target and task loaders skip invalid entries one by one and keep the valid ones. They only fail when nothing usable remains.
- `Include` is expanded during parsing, so included tasks run directly instead of being treated like a normal task. Include cycles still fail with an error.
- OS detection reads `/etc/os-release`, uses `ID` and `ID_LIKE`, and maps hosts to Debian, RedHat, Arch, or Suse families.
- Automated tests cover YAML parsing, include expansion, OS detection, and SSH command handling.
- When sudo is enabled, the password is sent through SSH stdin instead of being embedded in the command line. For automation, passwordless sudo is the recommended setup, and storing `sudo_password` in YAML should be avoided.
- Connection handling is split across smaller modules, and target loading resolves relative PEM paths from the YAML file before building each connection.
- SSH and SCP use `StrictHostKeyChecking=yes`, so target host keys must already exist in `known_hosts`.
- The release workflow runs on semantic version tags such as `0.0.1`, runs `cargo test --locked`, builds the release binary, and publishes it.
- The dependency set is smaller now; `regex` and `clearscreen` are no longer used.

## Github Action

Nonsible can also be executed through a Github Actions workflow. Here we have an execution example, where I have all the YAML files (the targets file and the tasks file) in a repository, along with the SSH keys.

It's important to change the permissions of the SSH keys using `chmod 400`, as shown in the example.

Relative PEM paths are resolved from the YAML file location before permissions are changed, so keys next to the target file work the same way as keys decoded from a secret.

The action skips a PEM path that does not exist instead of stopping before Nonsible runs. It also keeps the YAML path and resolved PEM paths quoted, which helps when filenames include spaces.

The action downloads the release asset that matches the action ref you invoke (for example `nonsible/nonsible@0.0.1`) instead of executing whatever happens to be the latest release.

If you invoke the action from a branch or commit SHA instead of a release tag, set `releaseTag` explicitly so the workflow still downloads the intended published binary.

The action reads its inputs through shell variables before building the command line, so user-supplied values are not interpolated directly into the shell script.

```yaml
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
    - name: Checkout del código
      uses: actions/checkout@v4

    - name: Chmod the keys
      run: |
        chmod 400 ./pem/piensa
        chmod 400 ./pem/raspi

    - name: Add hosts to known_hosts
      run: |
        ssh-keyscan -H 1.2.3.4 >> ~/.ssh/known_hosts
        ssh-keyscan -H 4.3.2.1 >> ~/.ssh/known_hosts

    - name: Execute Nonsible
      uses: nonsible/nonsible@0.0.1
      with:
        # Required arguments
        targetYAML: targets/targets1.yaml
        taskYAML: tasks/tasks1.yaml
        # The arguments bellow are optional
        continueonerror: false
        force: true
        nocolor: false
        debugoutput: false
```

---

## Inicio rápido

1. Descarga el archivo correspondiente al equipo desde el que ejecutarás Nonsible en la [última versión publicada](https://github.com/nonsible/nonsible/releases/latest).

   | Plataforma local | Archivo |
   | --- | --- |
   | Linux x64 | `nonsible` |
   | macOS con Apple Silicon | `nonsible-macos-arm64` |
   | macOS con Intel | `nonsible-macos-x86_64` |
   | Windows x64 | `nonsible-windows-x86_64.exe` |

   En Linux y macOS, renombra el archivo descargado a `nonsible`, ejecuta `chmod +x nonsible` y compruébalo con `./nonsible --help`.
   En Windows, renómbralo a `nonsible.exe` y ejecuta `.\nonsible.exe --help` en PowerShell.

2. Asegúrate de que el cliente OpenSSH proporciona `ssh` en el PATH local (`scp` también es necesario para copiar archivos).
   Usa un equipo Linux accesible con un servidor SSH, un archivo `/etc/os-release` legible y un usuario autorizado a conectarse con tu clave SSH.
   Sustituye la IP y el usuario de ejemplo por los tuyos. Si hace falta, carga tu clave en el agente SSH.

   ```bash
   ssh demo@192.0.2.10 'cat /etc/os-release'
   ```

   En la primera conexión, acepta la clave del servidor solo después de comprobar su huella con el administrador o desde la consola del servidor.
   OpenSSH guarda la clave en `known_hosts`, que Nonsible consulta para verificar la identidad del servidor.

3. En el directorio del binario, crea `hosts.yml` y `tasks.yml`. Usa el mismo usuario y la misma IP que en la comprobación por SSH.

   `hosts.yml`

   ```yaml
   - name: demo
     username: demo
     ip: 192.0.2.10
     sudo: false
   ```

   `tasks.yml`

   ```yaml
   - name: Check hostname
     task: Run
     command: hostname
   ```

4. Ejecuta `./nonsible hosts.yml tasks.yml` en Linux o macOS, o `.\nonsible.exe hosts.yml tasks.yml` en PowerShell.
   Nonsible indica que la tarea `Check hostname` se completó en `demo`. El comando se ejecuta sin sudo y no modifica el servidor.

## Español

Nonsible es una alternativa a Ansible. Es open source y desarrollada en **Rust**. La idea es no depender de factores como Python, ya que nos compromete a tener instalado Python en todas nuestras máquinas, entre otros requisitos.

En varias ocasiones me he encontrado con el problema de que no podía instalar _pip_, y tuve que tomar la alternativa de usar _pip3_ o incluso _python3 -m_. Esto me resulta muy poco intuitivo, cada vez que instalo Ansible tengo que hacer una bilguería distinta.

## Ventajas de Nonsible

1. Es multiplataforma.
   El proyecto está desarrollado en **Rust**, lo cual permite crear una build independientemente del sistema operativo en el que estemos trabajando.

2. Perfecto para pequeñas tareas.
   Este proyecto funciona muy bien para instalar un paquete en varios equipos, o actualizar todos los sistemas de nuestra empresa.

3. Es escalable.
   Podemos organizar las **conexiones** y las **tareas** en **2 archivos YAML**. Esto nos permite tener varios archivos YAML dependiendo de la tarea que queramos realizar en los equipos que queramos realizarlo. ¡Todo depende de como te quieras organizar tu mismo!.

4. Se adapta a tus necesidades.
   Nonsible puede usarse de varias maneras. Con una interfaz _completamente interactiva_, una interfaz _semi interactiva_, o de manera totalmente _desatendida_.

## Tipos de uso

Los tipos de uso son _completamente interactiva_, _semi interactiva_ y _desatendida_.

- Interactiva (Sin ningún argumento): En la manera interactiva tenemos que añadir nosotros las conexiones manualmente, aunque sí que podemos abrir un archivo YAML de tareas. Esta manera de ejecutar el Nonsible es muy útil cuando la tarea que tienes que realizar es sencilla o puntual.

- Semi-Interactiva (Con un argumento): El argumento que añadimos será un archivo YAML de targets (conexiones). La idea es cargar varias conexiones, ya que puede ser la tarea más tediosa de realizar, y a partir de ahí ya podemos instalar de manera imperativa o declarativa. Cuando se lanza un flujo declarativo, Nonsible prueba primero las conexiones cargadas.
  Es interesante porque podemos ver en la tabla las conexiones agregadas y sus detalles, ideal para comprobar si todos los datos están como deseamos.

- Desatendida (Con dos argumentos): Es la metodología perfecta para crear una automatización en un pipeline de CI/CD. El primer argumento sería un archivo YAML de targets (conexiones), y el segundo sería el archivo YAML de tareas.
  Este modo lee `/etc/os-release`, detecta la familia del sistema operativo remoto, prueba primero las conexiones cargadas, expande las entradas `Include` durante el parseo del YAML y después ejecuta las tareas resultantes paso a paso.

## Ejemplos de YAMLs
- Target YAML (conexiones): En este YAML vamos a definir los datos de nuestras conexiones. La idea es definirlos a modo de array.

```yaml
# Sin etiqueta
- name: ne
  username: nedd
  ip: 1.2.4.8
  sudo: true
  pem: ./pem/pemname2.pem

# Con etiqueta
- name: illo
  username: hola
  ip: 8.4.2.1
  sudo: true
  pem: ./pem/pemname1.pem
  labels:
    - tree
```

- Tasks YAML (tareas): Definimos las tareas que queremos realizar, en el orden deseado. Hay que definir las tareas a modo de array. El campo `package` acepta un paquete o varios tokens separados por espacios, así que también sirve para pasar flags y nombres de paquete juntos.

```yaml
# Instala un paquete, introduciendo su nombre
- name: Install tree
  task: Install
  package: tree

# Desinstala un paquete
- name: Uninstall tree
  task: Uninstall
  package: tree

# Executa un comando
- name: Simply run 1
  task: Run
  command: apt install tree -y

# Actualiza todas las dependencias del sistema
- name: UpdateAll
  task: UpdateAll
  package:

# Upgradea todas las dependencias del sistema
- name: UpgradeAll
  task: UpgradeAll
  package:

# Todas las tareas que hemos visto previamente se pueden etiquetar
- name: Update with label
  task: UpdateAll
  package:
  matchLabels:
    - testing

- name: Upgrade with label
  task: UpgradeAll
  package:
  matchLabels:
    - testing

- name: Install tree with label
  task: Install
  package: tree
  matchLabels:
    - prueba
    - testing

- name: Uninstall tree with label
  task: Uninstall
  package: tree
  matchLabels:
    - testing
```

## Labels y matchlabels
Si configuras una tarea con una matchlabel, esta tarea sólo será ejecutada por una conexión que tenga la misma etiqueta.
Esto te permite filtrar la ejecución de algunas tareas en algunas conexiones.

## Argumentos adicionales
- --help or -h: Imprime la ayuda en pantalla.
- --force: Ejecuta Nonsible incluso de una conexión ha fallado. Las tareas de las conexiones fallidas no serán ejecutadas.
- --continueonerror: Ejecuta Nonsible incluso si la conexión ha fallado, y tamibén ejecuta todas las tareas de esa conexión fallida.
- --no-color: Desactiva los colores ANSI en la salida.
- --debug-output: Muestra resúmenes de stdout/stderr cuando falla un comando remoto.

## Notas de implementación
- El YAML de tareas ahora se parsea con tipos definidos y validación más estricta.
- Los loaders de targets y tasks saltan las entradas inválidas una a una y conservan las válidas. Solo fallan si no queda nada utilizable.
- `Include` se expande durante el parseo, así que las tareas incluidas se ejecutan directamente y no como una tarea normal. Los ciclos de include siguen fallando con error.
- La detección del sistema operativo lee `/etc/os-release`, usa `ID` y `ID_LIKE`, y mapea el host a las familias Debian, RedHat, Arch o Suse.
- Hay tests automatizados para el parseo de YAML, la expansión de includes, la detección del sistema operativo y el manejo de comandos SSH.
- Cuando sudo está activado, la contraseña se envía por stdin a SSH en lugar de incrustarse en la línea de comando. Para automatización, es preferible usar sudo sin contraseña y evitar guardar `sudo_password` en YAML.
- El código de conexiones está repartido en módulos más pequeños, y la carga de targets resuelve las rutas PEM relativas desde el YAML antes de construir cada conexión.
- SSH y SCP usan `StrictHostKeyChecking=yes`, así que la clave del host debe existir previamente en `known_hosts`.
- El workflow de release se ejecuta con tags de versión semántica como `0.0.1`, corre `cargo test --locked`, compila el binario de release y publica el artefacto.
- La lista de dependencias es más pequeña; ya no se usan `regex` ni `clearscreen`.

## Github Action (Español)
Nonsible también se puede ejecutar a través un workflow de Github Actions. Aquí tenemos un ejemplo de ejecución, en el que tengo en un repositorio todos los archivos YAML (El archivo de targets y el de tasks), y también las claves SSH.

Es importante que cambiemos los permisos de las claves SSH, con un `chmod 400` como podemos ver en el ejemplo.

Las rutas PEM relativas se resuelven a partir de la ubicación del YAML antes de cambiar permisos, así que las claves junto al archivo de targets funcionan igual que las que vienen desde un secreto.

Si una ruta PEM no existe, el workflow la salta y sigue con las demás antes de ejecutar Nonsible. También deja entre comillas la ruta del YAML y las rutas PEM resueltas, así que los nombres con espacios se manejan mejor.

La action descarga el binario de la release asociada al ref con el que la invocas (por ejemplo `nonsible/nonsible@0.0.1`) en vez de ejecutar automáticamente la última release publicada.

Si invocas la action desde una rama o un commit SHA en lugar de un tag de release, define `releaseTag` para indicar qué binario publicado debe descargarse.

La action lee sus entradas mediante variables de shell antes de construir el comando, así que los valores enviados por el usuario no se interpolan directamente en el script de shell.

```yaml
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
    - name: Checkout del código
      uses: actions/checkout@v4

    - name: Chmod the keys
      run: |
        chmod 400 ./pem/piensa
        chmod 400 ./pem/raspi

    - name: Añadir hosts a known_hosts
      run: |
        ssh-keyscan -H 1.2.3.4 >> ~/.ssh/known_hosts
        ssh-keyscan -H 4.3.2.1 >> ~/.ssh/known_hosts

    - name: Execute Nonsible
      uses: nonsible/nonsible@0.0.1
      with:
        # Required arguments
        targetYAML: targets/targets1.yaml
        taskYAML: tasks/tasks1.yaml
        # The arguments bellow are optional
        continueonerror: false
        force: true
        nocolor: false
        debugoutput: false
```

## License / Licencia

Nonsible is open-source software distributed under the [MIT License](LICENSE).

Nonsible es software de código abierto distribuido bajo la [licencia MIT](LICENSE).
