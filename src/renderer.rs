use bytemuck::{Pod, Zeroable};
use palette::{LinSrgb, Srgb};
use std::{fmt, sync::Arc};
use wgpu::{
    Adapter, BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout,
    BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingType, BlendState, Buffer,
    BufferAddress, BufferBindingType, BufferDescriptor, BufferUsages, ColorTargetState,
    ColorWrites, CommandEncoderDescriptor, CompositeAlphaMode, CurrentSurfaceTexture, Device,
    DeviceDescriptor, FragmentState, Instance, InstanceDescriptor, LoadOp, MultisampleState,
    Operations, PipelineCompilationOptions, PipelineLayoutDescriptor, PresentMode, PrimitiveState,
    PrimitiveTopology, Queue, RenderPassColorAttachment, RenderPassDescriptor, RenderPipeline,
    RenderPipelineDescriptor, RequestAdapterOptions, ShaderStages, StoreOp, Surface,
    SurfaceColorSpace, SurfaceConfiguration, SurfaceTexture, TextureFormat, TextureUsages,
    TextureViewDescriptor, VertexAttribute, VertexBufferLayout, VertexState, VertexStepMode,
};
use winit::{dpi::PhysicalSize, event_loop::OwnedDisplayHandle, window::Window};

use crate::{
    Error,
    scene::{Color, Quad, Scene},
};

const INITIAL_QUAD_INSTANCE_BUFFER_SIZE: BufferAddress = 4096;
const QUAD_INSTANCE_ATTRIBUTES: [VertexAttribute; 3] =
    wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4];

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct Globals {
    viewport_size: [f32; 2],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct QuadInstance {
    origin: [f32; 2],
    size: [f32; 2],
    background: [f32; 4],
}

impl From<Quad> for QuadInstance {
    fn from(quad: Quad) -> Self {
        Self {
            origin: [quad.bounds.origin.x.0, quad.bounds.origin.y.0],
            size: [quad.bounds.size.width.0, quad.bounds.size.height.0],
            background: premultiplied_linear(quad.background),
        }
    }
}

pub(crate) struct Renderer {
    instance: Instance,
    adapter: Adapter,
    device: Device,
    queue: Queue,
    surface: Surface<'static>,
    surface_config: SurfaceConfiguration,
    window: Arc<Window>,
    background: Color,
    globals_buffer: Buffer,
    globals_bind_group_layout: BindGroupLayout,
    globals_bind_group: BindGroup,
    quad_pipeline: RenderPipeline,
    quad_instance_buffer: Buffer,
}

impl fmt::Debug for Renderer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Renderer")
            .field("surface_config", &self.surface_config)
            .field("background", &self.background)
            .finish_non_exhaustive()
    }
}

impl Renderer {
    /// Creates a renderer for the provided window.
    ///
    /// # Errors
    ///
    /// Returns an error when the surface, adapter, device, or surface configuration cannot be
    /// created.
    pub(crate) async fn new(
        display_handle: OwnedDisplayHandle,
        window: Arc<Window>,
        background: Color,
    ) -> Result<Self, Error> {
        let instance = Instance::new(InstanceDescriptor::new_with_display_handle_from_env(
            Box::new(display_handle),
        ));
        let surface = instance
            .create_surface(Arc::clone(&window))
            .map_err(Error::CreateSurface)?;
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..RequestAdapterOptions::default()
            })
            .await
            .map_err(Error::RequestAdapter)?;
        let (device, queue) = adapter
            .request_device(&DeviceDescriptor::default())
            .await
            .map_err(Error::RequestDevice)?;
        let surface_config = Self::surface_config(&surface, &adapter, window.inner_size())?;
        let globals_buffer = device.create_buffer(&BufferDescriptor {
            label: None,
            size: std::mem::size_of::<Globals>() as BufferAddress,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let globals_bind_group_layout =
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: None,
                entries: &[BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::VERTEX,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });
        let globals_bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &globals_bind_group_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: globals_buffer.as_entire_binding(),
            }],
        });
        let quad_pipeline =
            Self::create_quad_pipeline(&device, &globals_bind_group_layout, surface_config.format);
        let quad_instance_buffer =
            Self::create_quad_instance_buffer(&device, INITIAL_QUAD_INSTANCE_BUFFER_SIZE);
        let renderer = Self {
            instance,
            adapter,
            device,
            queue,
            surface,
            surface_config,
            window,
            background,
            globals_buffer,
            globals_bind_group_layout,
            globals_bind_group,
            quad_pipeline,
            quad_instance_buffer,
        };

        renderer.configure_surface();

        Ok(renderer)
    }

    pub(crate) fn resize(&mut self, size: PhysicalSize<u32>) {
        if self.surface_config.width == size.width && self.surface_config.height == size.height {
            return;
        }

        self.surface_config.width = size.width;
        self.surface_config.height = size.height;
        self.configure_surface();
    }

    /// Draws the scene and presents the current frame.
    ///
    /// # Errors
    ///
    /// Returns an error when the scene has more quads than the device can hold, or when the
    /// surface cannot recover from acquisition or validation failures.
    pub(crate) fn render(&mut self, scene: &Scene) -> Result<RenderOutcome, Error> {
        if self.surface_config.width == 0 || self.surface_config.height == 0 {
            return Ok(RenderOutcome::Skipped);
        }

        let quad_count = self.write_quads(scene.quads())?;
        let surface_texture = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(surface_texture) => surface_texture,
            CurrentSurfaceTexture::Suboptimal(surface_texture) => {
                drop(surface_texture);
                self.configure_surface();
                return Ok(RenderOutcome::NeedsRedraw);
            }
            CurrentSurfaceTexture::Timeout | CurrentSurfaceTexture::Occluded => {
                return Ok(RenderOutcome::Skipped);
            }
            CurrentSurfaceTexture::Outdated => {
                self.configure_surface();
                return Ok(RenderOutcome::NeedsRedraw);
            }
            CurrentSurfaceTexture::Lost => {
                self.recreate_surface()?;
                return Ok(RenderOutcome::NeedsRedraw);
            }
            CurrentSurfaceTexture::Validation => return Err(Error::SurfaceValidation),
        };

        self.write_globals();
        self.render_surface_texture(surface_texture, quad_count);

        Ok(RenderOutcome::Presented)
    }

    fn render_surface_texture(&self, surface_texture: SurfaceTexture, quad_count: u32) {
        let texture_view = surface_texture
            .texture
            .create_view(&TextureViewDescriptor::default());
        let color_attachment = Some(RenderPassColorAttachment {
            view: &texture_view,
            depth_slice: None,
            resolve_target: None,
            ops: Operations {
                load: LoadOp::Clear(clear_color(self.background)),
                store: StoreOp::Store,
            },
        });
        let color_attachments = [color_attachment];
        let mut encoder = self
            .device
            .create_command_encoder(&CommandEncoderDescriptor { label: None });

        {
            let mut render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: None,
                color_attachments: &color_attachments,
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });

            if quad_count > 0 {
                render_pass.set_pipeline(&self.quad_pipeline);
                render_pass.set_bind_group(0, &self.globals_bind_group, &[]);
                render_pass.set_vertex_buffer(0, self.quad_instance_buffer.slice(..));
                render_pass.draw(0..4, 0..quad_count);
            }
        }

        self.queue.submit([encoder.finish()]);
        self.window.pre_present_notify();
        self.queue.present(surface_texture);
    }

    #[expect(
        clippy::cast_precision_loss,
        reason = "Surface dimensions stay far below the range where f32 loses integer precision"
    )]
    fn write_globals(&self) {
        let globals = Globals {
            viewport_size: [
                self.surface_config.width as f32,
                self.surface_config.height as f32,
            ],
        };

        self.queue
            .write_buffer(&self.globals_buffer, 0, bytemuck::bytes_of(&globals));
    }

    fn write_quads(&mut self, quads: &[Quad]) -> Result<u32, Error> {
        let Ok(quad_count) = u32::try_from(quads.len()) else {
            return Err(Error::TooManyQuads { count: quads.len() });
        };

        if quad_count == 0 {
            return Ok(0);
        }

        let instances: Vec<QuadInstance> = quads.iter().copied().map(QuadInstance::from).collect();
        let contents: &[u8] = bytemuck::cast_slice(&instances);

        self.reserve_quad_instance_buffer(contents.len() as BufferAddress, quads.len())?;
        self.queue
            .write_buffer(&self.quad_instance_buffer, 0, contents);

        Ok(quad_count)
    }

    fn reserve_quad_instance_buffer(
        &mut self,
        required_size: BufferAddress,
        quad_count: usize,
    ) -> Result<(), Error> {
        if required_size <= self.quad_instance_buffer.size() {
            return Ok(());
        }

        let max_size = self.device.limits().max_buffer_size;
        if required_size > max_size {
            return Err(Error::TooManyQuads { count: quad_count });
        }

        let size = required_size
            .checked_next_power_of_two()
            .map_or(max_size, |size| size.min(max_size));
        self.quad_instance_buffer = Self::create_quad_instance_buffer(&self.device, size);

        Ok(())
    }

    fn recreate_surface(&mut self) -> Result<(), Error> {
        let previous_format = self.surface_config.format;

        self.surface = self
            .instance
            .create_surface(Arc::clone(&self.window))
            .map_err(Error::CreateSurface)?;
        self.surface_config = Self::surface_config(
            &self.surface,
            &self.adapter,
            PhysicalSize::new(self.surface_config.width, self.surface_config.height),
        )?;

        if self.surface_config.format != previous_format {
            self.quad_pipeline = Self::create_quad_pipeline(
                &self.device,
                &self.globals_bind_group_layout,
                self.surface_config.format,
            );
        }

        self.configure_surface();

        Ok(())
    }

    fn configure_surface(&self) {
        if self.surface_config.width == 0 || self.surface_config.height == 0 {
            return;
        }

        self.surface.configure(&self.device, &self.surface_config);
    }

    fn create_quad_pipeline(
        device: &Device,
        globals_bind_group_layout: &BindGroupLayout,
        format: TextureFormat,
    ) -> RenderPipeline {
        let shader = device.create_shader_module(wgpu::include_wgsl!("renderer/shaders.wgsl"));
        let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(globals_bind_group_layout)],
            immediate_size: 0,
        });
        let buffers = [Some(VertexBufferLayout {
            array_stride: std::mem::size_of::<QuadInstance>() as BufferAddress,
            step_mode: VertexStepMode::Instance,
            attributes: &QUAD_INSTANCE_ATTRIBUTES,
        })];
        // Quad colors are premultiplied on the CPU, see `premultiplied_linear`.
        let targets = [Some(ColorTargetState {
            format,
            blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            write_mask: ColorWrites::ALL,
        })];

        device.create_render_pipeline(&RenderPipelineDescriptor {
            label: None,
            layout: Some(&layout),
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs_quad"),
                compilation_options: PipelineCompilationOptions::default(),
                buffers: &buffers,
            },
            primitive: PrimitiveState {
                topology: PrimitiveTopology::TriangleStrip,
                ..PrimitiveState::default()
            },
            depth_stencil: None,
            multisample: MultisampleState::default(),
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("fs_quad"),
                compilation_options: PipelineCompilationOptions::default(),
                targets: &targets,
            }),
            multiview_mask: None,
            cache: None,
        })
    }

    fn create_quad_instance_buffer(device: &Device, size: BufferAddress) -> Buffer {
        device.create_buffer(&BufferDescriptor {
            label: None,
            size,
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    fn surface_config(
        surface: &Surface<'static>,
        adapter: &Adapter,
        size: PhysicalSize<u32>,
    ) -> Result<SurfaceConfiguration, Error> {
        let capabilities = surface.get_capabilities(adapter);
        let surface_format = capabilities
            .formats
            .iter()
            .copied()
            .find(TextureFormat::has_srgb_suffix)
            .or_else(|| capabilities.formats.first().copied())
            .ok_or(Error::UnsupportedSurface)?;
        let alpha_mode = if capabilities
            .alpha_modes
            .contains(&CompositeAlphaMode::Opaque)
        {
            CompositeAlphaMode::Opaque
        } else {
            capabilities
                .alpha_modes
                .first()
                .copied()
                .unwrap_or(CompositeAlphaMode::Auto)
        };

        Ok(SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode,
            view_formats: Vec::new(),
            color_space: SurfaceColorSpace::Auto,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RenderOutcome {
    Presented,
    Skipped,
    NeedsRedraw,
}

fn premultiplied_linear(color: Color) -> [f32; 4] {
    let linear: LinSrgb = Srgb::new(color.red, color.green, color.blue).into_linear();

    [
        linear.red * color.alpha,
        linear.green * color.alpha,
        linear.blue * color.alpha,
        color.alpha,
    ]
}

fn clear_color(color: Color) -> wgpu::Color {
    let [red, green, blue, alpha] = premultiplied_linear(color);

    wgpu::Color {
        r: f64::from(red),
        g: f64::from(green),
        b: f64::from(blue),
        a: f64::from(alpha),
    }
}
