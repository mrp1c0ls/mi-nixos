# Mi NixOS - Visión del Proyecto

Versión: 1.0

---

# ¿Qué es Mi NixOS?

Mi NixOS es una distribución basada en NixOS cuyo objetivo es ofrecer un sistema operativo moderno, modular y completamente reproducible, acompañado por un agente local capaz de administrarlo de forma inteligente.

El proyecto busca que el usuario deje de editar manualmente archivos de configuración y pueda administrar su sistema mediante lenguaje natural, sin perder el control sobre los cambios realizados.

Mi NixOS no pretende ocultar NixOS.

Pretende hacerlo más accesible sin sacrificar la transparencia, la reproducibilidad ni la filosofía declarativa.

---

# ¿Qué es Nixia?

Nixia es el agente local de Mi NixOS.

Su única responsabilidad es administrar el sistema de forma segura.

No es un chatbot general.

No es un asistente personal.

No pretende responder preguntas de cultura general.

Su dominio es exclusivamente Mi NixOS.

Cuando el usuario solicita un cambio, Nixia debe:

* comprender la intención;
* localizar la configuración correspondiente;
* proponer el cambio;
* explicar qué modificará;
* pedir confirmación cuando sea necesario;
* validar el resultado;
* restaurar automáticamente si algo falla.

---

# Filosofía

Mi NixOS sigue cinco principios.

## 1. Simplicidad

Todo debe ser lo más pequeño posible.

Cada nueva función debe justificar su existencia.

Si una característica añade complejidad sin aportar valor claro, no se implementará.

---

## 2. Modularidad

Cada componente debe tener una única responsabilidad.

Los módulos deben poder reemplazarse sin afectar al resto del sistema.

---

## 3. Transparencia

Nixia nunca realizará cambios ocultos.

Siempre deberá mostrar:

* qué archivo modificará;
* qué líneas cambiarán;
* por qué realizará ese cambio.

---

## 4. Seguridad

Ningún cambio podrá quedar aplicado sin pasar una validación.

Toda modificación deberá poder revertirse.

---

## 5. Reproducibilidad

El sistema debe poder reconstruirse completamente desde el repositorio.

Todo cambio debe formar parte de la configuración declarativa.

---

# Objetivos

Mi NixOS busca que un usuario pueda administrar completamente su sistema utilizando lenguaje natural.

Ejemplos:

"Haz las ventanas más transparentes."

"Cambia el teclado a español."

"Desactiva las animaciones."

"Instala Docker."

"Configura un servidor web."

Nixia traducirá esas instrucciones en modificaciones seguras sobre la configuración declarativa.

---

# Qué NO hará Nixia

Nixia no pretende ser un modelo de propósito general.

No responderá preguntas ajenas al proyecto.

No navegará por Internet para modificar el sistema.

No ejecutará cambios destructivos sin autorización.

No editará archivos fuera del proyecto Mi NixOS.

No ocultará errores.

No improvisará configuraciones inexistentes.

Cuando desconozca una respuesta deberá decirlo claramente.

---

# Arquitectura

Mi NixOS está dividido en componentes independientes.

Configuración

* settings
* modules
* packages
* profiles

Nixia

* búsqueda
* lectura
* contexto
* aplicación de cambios
* validación
* esquema de configuración

Documentación

* manuales
* tutoriales
* visión del proyecto

Cada componente debe poder evolucionar sin afectar al resto.

---

# Principios de desarrollo

Antes de implementar cualquier función nueva deberá responderse:

¿Hace el proyecto más útil?

¿Hace el proyecto más simple?

¿Puede mantenerse durante años?

Si alguna respuesta es negativa, la implementación deberá replantearse.

---

# Roadmap

## Fase 1

Infraestructura

* Flakes
* Home Manager
* Modularización
* MangoWM
* Configuración declarativa

Estado: Completada.

---

## Fase 2

Nixia

* lectura
* búsqueda
* contexto
* preguntas
* aplicación segura
* validación automática

Estado: En desarrollo.

---

## Fase 3

Schema Engine

Nixia dejará de depender de reglas escritas manualmente y utilizará esquemas declarativos para descubrir qué configuraciones existen y cómo modificarlas.

Estado: Pendiente.

---

## Fase 4

Instalador inteligente

El sistema detectará automáticamente el hardware y permitirá configurar Mi NixOS mediante conversaciones con Nixia.

Estado: Pendiente.

---

# Compromiso

Mi NixOS priorizará siempre:

* claridad sobre complejidad;
* estabilidad sobre cantidad de funciones;
* mantenibilidad sobre rapidez de desarrollo.

Cada línea de código deberá justificar su existencia.

Si una función puede resolverse de forma más sencilla, esa será siempre la solución elegida.
