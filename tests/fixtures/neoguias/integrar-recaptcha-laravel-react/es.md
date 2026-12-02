---
title: "Cómo integrar reCAPTCHA en Laravel con React"
slug: integrar-recaptcha-laravel-react
description: "Integra Google reCAPTCHA en Laravel con React usando Laracaptcha: formulario, validación del token, errores y pruebas."
date: 2026-12-08
category: react
tags: [laravel]
author: neeonez
draft: false
---

En este tutorial vamos a ver cómo utilizar **Google reCAPTCHA en Laravel con React**. Prepararemos un componente que recibe la configuración desde PHP, recoge el token de reCAPTCHA v2 y envía el formulario de contacto al servidor.

Además del caso con la casilla, veremos los ajustes para reCAPTCHA v3. La clave será coordinar el estado de React con la verificación del backend y renovar el token al terminar cada intento.

## Introducción

Para seguir los pasos conviene conocer estas herramientas:

- **PHP**: [Tutorial de PHP](/php/).
- **HTML**: [Tutorial de HTML](/html/).
- **React**: [Guía para trabajar con React](/tutorial-react/).
- **Node.js**: [Cómo instalar Node.js](/instalar-node-ubuntu/).
- **Consola**: [Introducción a la línea de comandos](/linea-de-comandos/).

Necesitarás PHP 8.3 o posterior y [Composer](https://getcomposer.org/). Para compilar la interfaz utilizaremos Node.js 24 y npm. El formulario terminado tendrá este aspecto:

![Formulario de contacto con Laravel, React y reCAPTCHA](/images/posts/integrar-recaptcha-laravel-react/formulario.webp)

## Instala las dependencias

[Laracaptcha](https://github.com/edulazaro/laracaptcha) evita que tengamos que cargar a mano el script de Google o gestionar directamente el montaje del widget. A partir de su versión 1.2 incluye un componente para React que expone el token y los métodos de reinicio y ejecución.

Partiendo de Laravel 13, instalaremos el paquete y prepararemos React con Vite:

```bash
composer create-project laravel/laravel:^13.0 contacto-recaptcha-react
cd contacto-recaptcha-react
composer require edulazaro/laracaptcha:^1.2
npm install react@^19.3 react-dom@^19.3
npm install -D @vitejs/plugin-react@^6.1
```

## Configura reCAPTCHA

Vamos a comenzar con reCAPTCHA v2 para ver la comprobación dentro de la interfaz. Google publica [este juego de claves para pruebas automáticas y desarrollo](https://developers.google.com/recaptcha/docs/faq); el aviso del widget recuerda que todavía no son las credenciales de producción:

```dotenv
CAPTCHA_DRIVER=recaptcha_v2
RECAPTCHA_KEY=6LeIxAcTAAAAAJcZVRqyHh71UMIEGNQ_MXjiZKhI
RECAPTCHA_SECRET=6LeIxAcTAAAAAGG-vFI1TnRWxMZNFuojJ4WifJWe

CACHE_STORE=file
SESSION_DRIVER=file
MAIL_MAILER=log
MAIL_FROM_ADDRESS=web@example.com
MAIL_FROM_NAME="Mi aplicación"
CONTACT_RECIPIENT=contacto@example.com
```

El archivo de sesión y la caché nos permiten probar este formulario sin preparar una base de datos. Si vienes de otra configuración, ejecuta `php artisan config:clear` después de modificar las variables.

## Prepara el correo de contacto

El envío terminará en una clase Mailable para mantener la preparación del correo fuera de la interfaz. El email introducido por el visitante se usará como dirección de respuesta y el receptor saldrá de nuestra configuración. Mientras probamos, Laravel escribirá el resultado en su log.

La clase y la plantilla de texto se pueden preparar desde la consola:

```bash
php artisan make:mail ContactMessage --view=mail.contact
```

Podemos definir el correo en `app/Mail/ContactMessage.php` utilizando un constructor con los tres datos de la consulta. El contenido se leerá de una plantilla de texto:

```php
<?php

namespace App\Mail;

use Illuminate\Mail\Mailable;
use Illuminate\Mail\Mailables\Address;
use Illuminate\Mail\Mailables\Content;
use Illuminate\Mail\Mailables\Envelope;

class ContactMessage extends Mailable
{
    public function __construct(
        public string $senderName,
        public string $senderEmail,
        public string $messageBody,
    ) {}

    public function envelope(): Envelope
    {
        return new Envelope(
            subject: 'Consulta desde la web',
            replyTo: [new Address($this->senderEmail, $this->senderName)],
        );
    }

    public function content(): Content
    {
        return new Content(text: 'mail.contact');
    }
}
```

Dentro de `resources/views/mail/contact.blade.php` vamos a mostrar la información que recibirá el destinatario:

```blade
Nombre: {{ $senderName }}
Email: {{ $senderEmail }}

{{ $messageBody }}
```

Añade `config/contact.php` para que el controlador recupere el destinatario sin aceptar una dirección enviada por React:

```php
<?php

return ['recipient' => env('CONTACT_RECIPIENT', 'contacto@example.com')];
```

Fíjate en que la dirección del visitante no reemplaza al remitente. Laravel la incorpora como respuesta al correo generado por el sitio.

## Valida el formulario en Laravel

La petición de React incluirá `name`, `email`, `message` y `captcha`. Validaremos los cuatro campos antes de continuar y responderemos con JSON para mostrar el resultado sin recargar. También entregaremos las opciones públicas de reCAPTCHA al cargar la página:

```bash
php artisan make:controller ContactController
```

```php
<?php

namespace App\Http\Controllers;

use App\Mail\ContactMessage;
use EduLazaro\Laracaptcha\Facades\Captcha;
use EduLazaro\Laracaptcha\Rules\Captcha as CaptchaRule;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Mail;
use Illuminate\View\View;

class ContactController extends Controller
{
    public function create(): View
    {
        return view('contact', ['captcha' => Captcha::props(action: 'contact')]);
    }

    public function store(Request $request): JsonResponse
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:100'],
            'email' => ['required', 'email', 'max:254'],
            'message' => ['required', 'string', 'min:10', 'max:3000'],
            'captcha' => ['required', CaptchaRule::make(action: 'contact')],
        ]);

        Mail::to(config('contact.recipient'))->send(new ContactMessage(
            $data['name'], $data['email'], $data['message'],
        ));

        return response()->json(['message' => 'Hemos recibido tu mensaje.']);
    }
}
```

## Define las rutas

Añade en `routes/web.php` los endpoints que utilizará el componente. Al mantenerlos en el grupo web podremos usar la sesión y el token CSRF que insertaremos en la cabecera de la petición:

```php
<?php

use App\Http\Controllers\ContactController;
use Illuminate\Support\Facades\Route;

Route::get('/contacto', [ContactController::class, 'create'])->name('contact.create');
Route::post('/contacto', [ContactController::class, 'store'])
    ->middleware('throttle:5,1')->name('contact.send');
```

## Configura Vite para React

La configuración de `vite.config.js` necesita el compilador de React y el alias del widget de reCAPTCHA. Vamos a dejarla así:

```js
import { defineConfig } from 'vite';
import laravel from 'laravel-vite-plugin';
import react from '@vitejs/plugin-react';

export default defineConfig({
    plugins: [
        laravel({ input: ['resources/js/app.jsx'], refresh: true }),
        react(),
    ],
    resolve: {
        alias: {
            '@laracaptcha': new URL('./vendor/edulazaro/laracaptcha/resources/js', import.meta.url).pathname,
        },
    },
});
```

Las fuentes del componente React vienen con Laracaptcha en `vendor`. Mediante el alias podremos importarlas sin añadir otro paquete de npm.

## Monta el formulario en la vista

Para montar el formulario prepararemos `resources/views/contact.blade.php`. El elemento raíz almacenará las opciones de reCAPTCHA y el destino de la petición:

```blade
<!doctype html>
<html lang="es">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>Formulario de contacto</title>
    <link rel="stylesheet" href="{{ asset('contacto.css') }}">
    <meta name="csrf-token" content="{{ csrf_token() }}">
    @viteReactRefresh
    @vite('resources/js/app.jsx')
</head>
<body>
<div id="contact-app"
    data-captcha="{{ json_encode($captcha) }}"
    data-endpoint="{{ route('contact.send') }}"></div>
</body>
</html>
```

Vamos a crear la raíz de React en `resources/js/app.jsx` a partir de los datos de esa vista:

```jsx
import { createRoot } from 'react-dom/client';
import ContactForm from './ContactForm.jsx';

const element = document.getElementById('contact-app');

createRoot(element).render(
    <ContactForm captcha={JSON.parse(element.dataset.captcha)} endpoint={element.dataset.endpoint} />
);
```

## Construye el formulario con React

Ahora vamos con `resources/js/ContactForm.jsx`. Los campos serán controlados por React y el token se actualizará desde `onToken`. El resto del estado nos servirá para representar los errores, la confirmación y el proceso de envío:

```jsx
import { useRef, useState } from 'react';
import { Captcha } from '@laracaptcha/react';

export default function ContactForm({ captcha, endpoint }) {
    const [form, setForm] = useState({ name: '', email: '', message: '', captcha: '' });
    const [errors, setErrors] = useState({});
    const [notice, setNotice] = useState('');
    const [busy, setBusy] = useState(false);
    const captchaWidget = useRef(null);

    function update(field, value) {
        setForm((current) => ({ ...current, [field]: value }));
    }

    async function submit(event) {
        event.preventDefault();
        setBusy(true);
        setErrors({});
        setNotice('');

        try {
            const response = await fetch(endpoint, {
                method: 'POST',
                headers: {
                    Accept: 'application/json',
                    'Content-Type': 'application/json',
                    'X-CSRF-TOKEN': document.querySelector('meta[name="csrf-token"]').content,
                },
                body: JSON.stringify(form),
            });
            const result = await response.json();

            if (!response.ok) {
                setErrors(result.errors ?? { form: ['El envío ha fallado. Espera unos segundos y vuelve a intentarlo.'] });
                return;
            }

            setNotice(result.message);
            setForm({ name: '', email: '', message: '', captcha: '' });
        } catch {
            setErrors({ form: ['No se pudo completar la petición. Comprueba tu conexión antes de volver a intentarlo.'] });
        } finally {
            setBusy(false);
            captchaWidget.current?.reset();
            update('captcha', '');
        }
    }

    return (
        <main>
            <p className="eyebrow">reCAPTCHA · Laravel + React</p>
            <h1>Escríbenos</h1>
            <p>Envíanos tu consulta desde este formulario.</p>
            {notice && <p className="success" role="status">{notice}</p>}
            {errors.form && <p className="error" role="alert">{errors.form[0]}</p>}

            <form onSubmit={submit}>
                <label htmlFor="name">Nombre</label>
                <input id="name" value={form.name} onChange={(e) => update('name', e.target.value)} required maxLength={100} autoComplete="name" />
                {errors.name && <p className="error">{errors.name[0]}</p>}

                <label htmlFor="email">Email</label>
                <input id="email" type="email" value={form.email} onChange={(e) => update('email', e.target.value)} required maxLength={254} autoComplete="email" />
                {errors.email && <p className="error">{errors.email[0]}</p>}

                <label htmlFor="message">Mensaje</label>
                <textarea id="message" value={form.message} onChange={(e) => update('message', e.target.value)} required minLength={10} maxLength={3000} />
                {errors.message && <p className="error">{errors.message[0]}</p>}

                <div className="captcha">
                    <Captcha {...captcha} ref={captchaWidget} language="es"
                        onToken={(token) => update('captcha', token)}
                        onError={() => setErrors({ captcha: ['No se ha cargado el captcha. Recarga la página.'] })} />
                    {errors.captcha && <p className="error">{errors.captcha[0]}</p>}
                </div>
                <button disabled={busy || !form.captcha}>{busy ? 'Enviando…' : 'Enviar mensaje'}</button>
            </form>
        </main>
    );
}
```

`captchaWidget.current` nos da acceso a los métodos del componente. Después del POST llamaremos a `reset()` y eliminaremos del estado el token anterior. Si el visitante corrige los datos o decide mandar otra consulta, deberá disponer de una respuesta nueva.

En `update` utilizamos la forma funcional de `setForm`, que conserva los cambios recientes cuando Google responde de manera asíncrona. El encabezado `Accept` permite recibir los errores de Laravel como JSON y `X-CSRF-TOKEN` mantiene protegida la petición web.

## Añade los estilos

El estilo del formulario puede ir en `public/contacto.css`, que cargaremos desde Blade. Con estas reglas tendremos una tarjeta sencilla y avisos de error diferenciados sin añadir otra dependencia a React:

```css
* { box-sizing: border-box; }
body { margin: 0; background: #f2f5f9; color: #172033; font: 16px/1.5 system-ui, sans-serif; }
main { width: min(560px, calc(100% - 32px)); margin: 40px auto; padding: 24px; background: white; border: 1px solid #dce3ed; border-radius: 16px; }
h1 { margin: 4px 0 12px; font-size: 28px; }
.eyebrow { color: #4255b5; font-weight: 700; font-size: 14px; }
label { display: block; margin: 16px 0 5px; font-weight: 600; }
input, textarea { width: 100%; padding: 10px; border: 1px solid #aab6c7; border-radius: 6px; font: inherit; }
textarea { min-height: 100px; resize: vertical; }
.captcha { margin: 20px 0; }
button { width: 100%; padding: 12px; color: white; background: #344caa; border: 0; border-radius: 7px; font: inherit; cursor: pointer; }
button:disabled { opacity: .6; cursor: wait; }
.error { color: #a31521; }
.success { padding: 10px; background: #e5f5eb; color: #195e35; }
@media (max-width: 420px) { main { width: calc(100% - 16px); padding: 12px; margin: 16px auto; } }
```

## Prueba el formulario

Ejecuta la compilación y abre `/contacto` en el servidor local. Tras resolver la casilla y enviar, React mostrará la respuesta del backend. Comprueba también el archivo `storage/logs/laravel.log`, donde aparecerá el correo generado.

Construye los archivos de React antes de probar el servidor:

```bash
npm run build
php artisan serve
```

Para observar el correo que crea Laravel, abre el log:

```bash
tail -f storage/logs/laravel.log
```

## Adapta la integración a reCAPTCHA v3

Podemos cambiar el proveedor a v3 utilizando claves registradas para esa versión. No reutilices el par de pruebas de v2 para comprobar puntuaciones. Las variables serán las siguientes:

```dotenv
CAPTCHA_DRIVER=recaptcha_v3
RECAPTCHA_V3_KEY=tu_clave_publica_v3
RECAPTCHA_V3_SECRET=tu_clave_secreta_v3
RECAPTCHA_V3_MIN_SCORE=0.5
```

Añade dentro de `try`, antes de construir la petición, la ejecución del captcha:

```js
const token = await captchaWidget.current.execute();
if (!token) {
    throw new Error('No se pudo obtener el token.');
}
```

En esa misma petición, sustituye el cuerpo por `body: JSON.stringify({ ...form, captcha: token })`. Usamos el valor devuelto por `execute()` directamente para que el envío no dependa de cuándo se actualice el estado de React.

El valor inicial de puntuación es `0.5`; podrás adaptarlo al observar resultados reales. La [referencia de reCAPTCHA v3](https://developers.google.com/recaptcha/docs/v3) describe ese proceso. Además de la puntuación, la regla exigirá el nombre de acción `contact`.

## Revisa la configuración del servidor

En producción, emplea HTTPS y las credenciales del sitio en lugar de las de pruebas. Puedes configurar también la lista de hostnames que Laravel considerará válidos:

```dotenv
CAPTCHA_HOSTNAMES=ejemplo.com,www.ejemplo.com
```

Sustituye esos nombres por los que utilice tu aplicación. La [documentación de verificación de Google](https://developers.google.com/recaptcha/docs/verify) exige comprobar el token en dos minutos y permite usarlo una vez. No envíes la clave secreta a React.

Para recibir el correo configura `MAIL_MAILER` con tu proveedor. Si el envío se ejecuta mediante una cola, conserva la verificación de Google en la petición que origina el trabajo.

## Comprueba la validación con tests

El controlador también se puede probar de forma aislada del servicio de Google. Para ello usaremos `Captcha::fake()` dentro del test; con `Captcha::fake(false)` podremos comprobar que una respuesta rechazada bloquea la operación.

El primer paso será generar la clase de prueba:

```bash
php artisan make:test ContactFormTest --phpunit
```

Incluye en el archivo los imports siguientes y coloca la comprobación dentro de la clase de prueba:

```php
use App\Mail\ContactMessage;
use EduLazaro\Laracaptcha\Facades\Captcha;
use Illuminate\Support\Facades\Mail;

public function test_contact_form_sends_a_verified_message(): void
{
    Captcha::fake();
    Mail::fake();

    $this->postJson('/contacto', [
        'name' => 'Edu',
        'email' => 'edu@example.com',
        'message' => 'Una consulta de prueba para el formulario.',
        'captcha' => 'test-token',
    ])->assertOk();

    Mail::assertSent(ContactMessage::class);
}
```

Ejecuta el test desde `php artisan test --filter=ContactFormTest`. La cobertura puede ampliarse intentando mandar sin captcha, con una respuesta rechazada y con la misma respuesta dos veces.

## Finalizando

La integración de reCAPTCHA con React y Laravel queda preparada para recibir consultas y presentar los errores sin abandonar la página. Si cambias a v3, recuerda ejecutar el captcha al enviar y utilizar el token devuelto directamente, evitando depender de una actualización de estado pendiente.

- ::: if-published post="integrar-turnstile-laravel-react"
  **Turnstile con React**: [Cómo integrar Turnstile en Laravel con React](/integrar-turnstile-laravel-react/).
  :::

- ::: if-published post="integrar-recaptcha-laravel"
  **reCAPTCHA con Blade**: [Cómo integrar reCAPTCHA en Laravel](/integrar-recaptcha-laravel/).
  :::

- ::: if-published post="integrar-recaptcha-laravel-livewire"
  **reCAPTCHA con Livewire**: [Cómo integrar reCAPTCHA en Laravel con Livewire](/integrar-recaptcha-laravel-livewire/).
  :::

- ::: if-published post="integrar-recaptcha-laravel-vue"
  **reCAPTCHA con Vue**: [Cómo integrar reCAPTCHA en Laravel con Vue](/integrar-recaptcha-laravel-vue/).
  :::

- ::: if-published post="integrar-recaptcha-laravel-svelte"
  **reCAPTCHA con Svelte**: [Cómo integrar reCAPTCHA en Laravel con Svelte](/integrar-recaptcha-laravel-svelte/).
  :::

Esto ha sido todo. ¡Espero que te resulte útil!
