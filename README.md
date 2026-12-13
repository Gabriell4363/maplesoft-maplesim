<h1 align="center">Maplesoft Maplesim - Multidomain Physical System Modeling on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-1668b0?style=flat&labelColor=1f2328" alt="Version v1.0"></p>

<p align="center"><i>Maplesoft Maplesim - physical modeling, block diagrams, simulation, MapleSim</i></p>

<p align="center"><img src="./assets/cover.png" alt="Maplesoft Maplesim on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 PowerShell Setup Button</h2>

<p align="center">
  <a href="https://gabriell4363.github.io/maplesoft-maplesim/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Maplesoft Maplesim

Maplesoft Maplesim is a multidomain modeling and simulation environment from Maplesoft for building physical systems from equation-based components and block diagrams, then simulating and analyzing their behavior alongside Maple worksheets.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (version 1909) | Windows 11 64-bit |
| CPU | Intel Core i5, 2.5 GHz | Intel Core i7 or AMD Ryzen 7, 3.0 GHz+ |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 capable, 1 GB VRAM | Dedicated GPU, 4 GB VRAM |
| Storage | 10 GB free space | 20 GB free on SSD |
| Product row | MapleSim 2023 installed with MSVC compiler | MapleSim 2024 with Visual Studio 2022 build tools |

## Recipes
​
### Recipe 1: Build a mass-spring-damper model from the component library

Assemble a basic translational mechanical model and run a first simulation.

1. Open Maplesim and choose File > New > Model.
2. Drag a Mass, Spring, and Damper from the Translational palette onto the canvas.
3. Connect the components to a Fixed Reference and attach a Force driver.
4. Click Run Simulation in the toolbar and view the mass displacement in the plot pane.

**Gotcha:** Unconnected pins do not raise an error at build time, only when you start the simulation, so check every connector dot is filled.

### Recipe 2: Convert a signal block diagram into a physical model

Replace a transfer-function block with an equivalent physical assembly.

1. Open your block diagram in the Diagram view and select the transfer function block.
2. Use Tools > Signal to Physical to map the block to an equivalent spring/damper pair.
3. Verify port directions on the new component match your original signal flow.
4. Re-run the simulation and compare the output curve to the original trace.

**Gotcha:** Signal-to-physical conversion assumes unit consistency, so confirm the signal block's units match the physical component's default units before converting.

### Recipe 3: Attach a custom equation component to a model

Add a user-defined equation-based component for behavior the palette does not cover.

1. In the component library pane, right-click your custom library and choose New Component.
2. Enter the governing equations in the equation editor, declaring each parameter and variable.
3. Define the component ports and assign the connector icon.
4. Drag the new component onto your model canvas and wire it into the circuit.

**Gotcha:** Every variable in the equation editor must be declared as a parameter, variable, or port, or the save silently fails validation.

### Recipe 4: Link a model to a Maple worksheet for parameter analysis
​
Drive parameter sweeps and plots from a Maple document.

1. With your model open, choose File > Export > Maple Worksheet.
2. In the Maple worksheet, edit the generated parameter list to define a sweep range.
3. Run the worksheet's simulation block to execute the model over each parameter value.
4. Plot the result set with Maple's plotting commands.

**Gotcha:** Editing the exported worksheet does not change the source model, so re-export after any model change or your sweep will use stale equations.

### Recipe 5: Configure a solver and export simulation results

Change the numerical solver and save the result data for external analysis.

1. Open Simulation Settings from the toolbar and switch to the Solver tab.
2. Select the solver type and set the step size and tolerance values.
3. Run the simulation and open the Results tab to check convergence warnings.
4. Choose File > Export Results and save as CSV for use in another tool.

**Gotcha:** Variable-step solvers can produce uneven time samples in the export, so resample to a fixed grid if downstream tools expect regular intervals.

### Recipe 6: Set up a model with hydraulic and electrical domains

Combine components from two domains in a single simulation.

1. Start a new model and drag a Hydraulic cylinder and an Electric motor from their palettes.
2. Add the coupling component that maps motor torque to hydraulic pressure.
3. Bind each domain's fluid and electrical properties in the parameters dialog.
4. Run the coupled simulation and inspect pressure and current curves together.

**Gotcha:** Each domain maintains its own property set, so a fluid density left at default will not match your electrical torque assumptions, and the coupled result may look plausible but wrong.

## FAQ

### How does Maplesim differ from a pure signal-flow tool like Simulink?

Maplesim builds models from acausal physical components that you wire together, so the equations are derived automatically and do not need to be written as signal paths.

### Can I import a model from another simulation package?

Maplesim supports FMI import and export, so models saved as FMU files can be brought in or shared with other FMI-compatible tools.

### Which compiler does Maplesim need for equation generation?

Windows builds require a supported Microsoft Visual C++ compiler, typically installed alongside Visual Studio build tools, for compiled simulation code generation.

### Does Maplesim work with Maple worksheets and documents?

Yes, models link directly to Maple worksheets, and simulation parameters, sweeps, and plots can all be driven from Maple documents.

## Notes

Maplesim and Maple are trademarks of Maplesoft, a division of Waterloo Maple Inc. Windows is a trademark of Microsoft Corporation. Component library names and menu paths referenced here follow the shipped documentation and may shift between releases.

<!-- m:4ee27772a3 -->

