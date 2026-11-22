use std::{collections::HashMap, sync::Arc};
use wgpu::{
    BindGroupLayout, BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingType,
    BufferBindingType, Color, ColorTargetState, ColorWrites, CommandEncoderDescriptor,
    CompareFunction, CurrentSurfaceTexture, DepthBiasState, DepthStencilState, Device,
    DeviceDescriptor, ExperimentalFeatures, Extent3d, Features, FragmentState, IndexFormat,
    Instance, Limits, LoadOp, MemoryHints, MultisampleState, Operations,
    PipelineCompilationOptions, PipelineLayoutDescriptor, PowerPreference, PrimitiveState,
    PrimitiveTopology, Queue, RenderPassColorAttachment, RenderPassDepthStencilAttachment,
    RenderPassDescriptor, RenderPipeline, RenderPipelineDescriptor, RequestAdapterOptions,
    SamplerBindingType, ShaderModuleDescriptor, ShaderSource, ShaderStages, StencilState, StoreOp,
    Surface, SurfaceConfiguration, TextureDescriptor, TextureDimension, TextureFormat,
    TextureSampleType, TextureUsages, TextureView, TextureViewDescriptor, TextureViewDimension,
    Trace, VertexState,
};
use winit::{dpi::PhysicalSize, window::Window};

use crate::{
    Assets, EntityID, EnvironmentUniform, GpuEnvironment, GpuTexture, Material, MaterialID,
    MaterialUniform, MeshID, Texture, TextureID,
    render::{Camera, GpuEntity, GpuMaterial, GpuMesh, TransformUniform, Vertex},
    world::World,
};

const CLEAR_COLOR: Color = Color {
    r: 0.015,
    g: 0.019,
    b: 0.035,
    a: 1.0,
};

pub struct Renderer {
    window: Option<Arc<Window>>,
    surface: Option<Surface<'static>>,
    device: Device,
    queue: Queue,
    config: Option<SurfaceConfiguration>,
    depth_texture: wgpu::Texture,
    depth_view: TextureView,
    transform_bind_group_layout: BindGroupLayout,
    material_bind_group_layout: BindGroupLayout,
    texture_bind_group_layout: BindGroupLayout,
    pipeline: RenderPipeline,
    default_gpu_material: GpuMaterial,
    fallback_texture: GpuTexture,
    gpu_meshes: HashMap<MeshID, GpuMesh>,
    gpu_entities: HashMap<EntityID, GpuEntity>,
    gpu_materials: HashMap<MaterialID, GpuMaterial>,
    gpu_textures: HashMap<TextureID, GpuTexture>,
    gpu_environment: GpuEnvironment,
}

impl Renderer {
    pub async fn new(window: Arc<Window>) -> Self {
        let size = window.inner_size();

        let instance = Instance::default();

        let surface = instance
            .create_surface(window.clone())
            .expect("Failed to create the Surface.");

        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                compatible_surface: Some(&surface),
                power_preference: PowerPreference::HighPerformance,
                force_fallback_adapter: false,
                apply_limit_buckets: false,
            })
            .await
            .expect("We couldn’t find a suitable GPU.");

        let (device, queue) = adapter
            .request_device(&DeviceDescriptor {
                label: Some("Device"),
                required_features: Features::default(),
                required_limits: Limits::defaults(),
                experimental_features: ExperimentalFeatures::disabled(),
                memory_hints: MemoryHints::Performance,
                trace: Trace::Off,
            })
            .await
            .expect("Failed to obtain Device");

        let config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("Failed to retrieve the Surface config");

        surface.configure(&device, &config);

        let (depth_texture, depth_view) =
            Renderer::create_depth_resources(&device, size.width.max(1), size.height.max(1));

        let transform_bind_group_layout =
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: Some("Transform Bind Group Layout"),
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

        let material_bind_group_layout =
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: Some("Material Bind Group Layout"),
                entries: &[BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let texture_bind_group_layout =
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: Some("Texture Bind Group Layout"),
                entries: &[
                    BindGroupLayoutEntry {
                        binding: 0,
                        visibility: ShaderStages::FRAGMENT,
                        ty: BindingType::Texture {
                            sample_type: TextureSampleType::Float { filterable: true },
                            view_dimension: TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    BindGroupLayoutEntry {
                        binding: 1,
                        visibility: ShaderStages::FRAGMENT,
                        ty: BindingType::Sampler(SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });

        let environment_bind_group_layout =
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: Some("Environment Bind Group Layout"),
                entries: &[BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("Mesh Shader"),
            source: ShaderSource::Wgsl(include_str!("mesh.wgsl").into()),
        });

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("Mesh Pipeline Layout"),
            bind_group_layouts: &[
                Some(&transform_bind_group_layout),
                Some(&material_bind_group_layout),
                Some(&texture_bind_group_layout),
                Some(&environment_bind_group_layout),
            ],
            immediate_size: 0,
        });

        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Mesh Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: PipelineCompilationOptions::default(),
                buffers: &[Some(Vertex::layout())],
            },
            primitive: PrimitiveState {
                topology: PrimitiveTopology::TriangleList,
                ..Default::default()
            },
            depth_stencil: Some(DepthStencilState {
                format: TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::Less),
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
            multisample: MultisampleState::default(),
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: PipelineCompilationOptions::default(),
                targets: &[Some(ColorTargetState {
                    format: config.format,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });

        let default_material = Material::default();
        let default_gpu_material = GpuMaterial::new(&device, &material_bind_group_layout);

        queue.write_buffer(
            &default_gpu_material.uniform_buffer,
            0,
            bytemuck::bytes_of(&MaterialUniform::new(
                default_material.base_color,
                default_material.uv_scale.to_array(),
                default_material.uv_offset.to_array(),
            )),
        );

        let fallback_texture = GpuTexture::new(
            &Texture::default(),
            &device,
            &queue,
            &texture_bind_group_layout,
        );

        let gpu_environment = GpuEnvironment::new(&device, &environment_bind_group_layout);

        Self {
            window: Some(window),
            surface: Some(surface),
            device,
            queue,
            config: Some(config),
            depth_texture,
            depth_view,
            transform_bind_group_layout,
            material_bind_group_layout,
            texture_bind_group_layout,
            pipeline,
            default_gpu_material,
            fallback_texture,
            gpu_meshes: HashMap::default(),
            gpu_entities: HashMap::default(),
            gpu_materials: HashMap::default(),
            gpu_textures: HashMap::default(),
            gpu_environment,
        }
    }

    pub fn new_offscreen(
        device: Device,
        queue: Queue,
        format: TextureFormat,
        width: u32,
        height: u32,
    ) -> Self {
        let (depth_texture, depth_view) = Renderer::create_depth_resources(&device, width, height);

        let transform_bind_group_layout =
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: Some("Transform Bind Group Layout"),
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

        let material_bind_group_layout =
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: Some("Material Bind Group Layout"),
                entries: &[BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let texture_bind_group_layout =
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: Some("Texture Bind Group Layout"),
                entries: &[
                    BindGroupLayoutEntry {
                        binding: 0,
                        visibility: ShaderStages::FRAGMENT,
                        ty: BindingType::Texture {
                            sample_type: TextureSampleType::Float { filterable: true },
                            view_dimension: TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    BindGroupLayoutEntry {
                        binding: 1,
                        visibility: ShaderStages::FRAGMENT,
                        ty: BindingType::Sampler(SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });

        let environment_bind_group_layout =
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: Some("Environment Bind Group Layout"),
                entries: &[BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("Mesh Shader"),
            source: ShaderSource::Wgsl(include_str!("mesh.wgsl").into()),
        });

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("Mesh Pipeline Layout"),
            bind_group_layouts: &[
                Some(&transform_bind_group_layout),
                Some(&material_bind_group_layout),
                Some(&texture_bind_group_layout),
                Some(&environment_bind_group_layout),
            ],
            immediate_size: 0,
        });

        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Mesh Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: PipelineCompilationOptions::default(),
                buffers: &[Some(Vertex::layout())],
            },
            primitive: PrimitiveState {
                topology: PrimitiveTopology::TriangleList,
                ..Default::default()
            },
            depth_stencil: Some(DepthStencilState {
                format: TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::Less),
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
            multisample: MultisampleState::default(),
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: PipelineCompilationOptions::default(),
                targets: &[Some(ColorTargetState {
                    format: format,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });

        let default_material = Material::default();
        let default_gpu_material = GpuMaterial::new(&device, &material_bind_group_layout);

        queue.write_buffer(
            &default_gpu_material.uniform_buffer,
            0,
            bytemuck::bytes_of(&MaterialUniform::new(
                default_material.base_color,
                default_material.uv_scale.to_array(),
                default_material.uv_offset.to_array(),
            )),
        );

        let fallback_texture = GpuTexture::new(
            &Texture::default(),
            &device,
            &queue,
            &texture_bind_group_layout,
        );

        let gpu_environment = GpuEnvironment::new(&device, &environment_bind_group_layout);

        Self {
            window: None,
            surface: None,
            device,
            queue,
            config: None,
            depth_texture,
            depth_view,
            transform_bind_group_layout,
            material_bind_group_layout,
            texture_bind_group_layout,
            pipeline,
            default_gpu_material,
            fallback_texture,
            gpu_meshes: HashMap::default(),
            gpu_entities: HashMap::default(),
            gpu_materials: HashMap::default(),
            gpu_textures: HashMap::default(),
            gpu_environment,
        }
    }

    pub fn render(&mut self, camera: &Camera, world: &World, assets: &Assets) {
        self.sync_entities(world);
        self.sync_meshes(assets);
        self.sync_materials(assets);
        self.sync_textures(assets);
        self.sync_environment(world);

        let mut needs_reconfigure = false;

        let frame = match self.surface.as_mut().unwrap().get_current_texture() {
            CurrentSurfaceTexture::Success(t) => t,

            CurrentSurfaceTexture::Suboptimal(t) => {
                needs_reconfigure = true;
                t
            }

            CurrentSurfaceTexture::Timeout => return,

            CurrentSurfaceTexture::Occluded => return,

            CurrentSurfaceTexture::Outdated => {
                self.reconfigure_surface();
                return;
            }

            CurrentSurfaceTexture::Lost => {
                self.reconfigure_surface();
                return;
            }

            CurrentSurfaceTexture::Validation => {
                panic!("wgpu surface validation error — see wgpu logs for details");
            }
        };

        let surface_view = frame.texture.create_view(&TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&CommandEncoderDescriptor::default());

        {
            let mut render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &surface_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(CLEAR_COLOR),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.0),
                        store: StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });

            let view_matrix = camera.view_matrix();
            let projection_matrix = camera.projection_matrix(
                self.config.as_mut().unwrap().width as f32
                    / self.config.as_mut().unwrap().height as f32,
            );

            let projection_view = projection_matrix * view_matrix;

            render_pass.set_pipeline(&self.pipeline);

            render_pass.set_bind_group(3, Some(&self.gpu_environment.bind_group), &[]);

            for (entity_id, entity) in &world.entities {
                if let Some(renderable) = entity.renderable.as_ref() {
                    if !renderable.visible {
                        continue;
                    }

                    let gpu_entity = self
                        .gpu_entities
                        .get(&entity_id)
                        .expect("GpuEntity missing after synchronization");

                    let gpu_mesh = self
                        .gpu_meshes
                        .get(&renderable.mesh_id)
                        .expect("GpuMesh missing after synchronization");

                    if let Some(material_id) = renderable.material_id.as_ref() {
                        let gpu_material = self
                            .gpu_materials
                            .get(material_id)
                            .expect("GpuMaterial missing after synchronization");

                        render_pass.set_bind_group(1, Some(&gpu_material.bind_group), &[]);

                        if let Some(texture) =
                            &assets.material_storage.get(material_id).unwrap().texture_id
                        {
                            let gpu_texture = self
                                .gpu_textures
                                .get(texture)
                                .expect("GpuTexture missing after synchronization");

                            render_pass.set_bind_group(2, Some(&gpu_texture.bind_group), &[]);
                        } else {
                            render_pass.set_bind_group(
                                2,
                                Some(&self.fallback_texture.bind_group),
                                &[],
                            );
                        }
                    } else {
                        render_pass.set_bind_group(
                            1,
                            Some(&self.default_gpu_material.bind_group),
                            &[],
                        );
                        render_pass.set_bind_group(2, Some(&self.fallback_texture.bind_group), &[]);
                    }

                    self.queue.write_buffer(
                        &gpu_entity.uniform_buffer,
                        0,
                        bytemuck::bytes_of(&TransformUniform::new(
                            world.model_matrix(*entity_id).to_cols_array(),
                            projection_view.to_cols_array(),
                        )),
                    );

                    render_pass.set_vertex_buffer(0, gpu_mesh.vertex_buffer.slice(..));
                    render_pass
                        .set_index_buffer(gpu_mesh.index_buffer.slice(..), IndexFormat::Uint32);

                    render_pass.set_bind_group(0, Some(&gpu_entity.uniform_bind_group), &[]);
                    render_pass.draw_indexed(0..gpu_mesh.index_count, 0, 0..1);
                } else {
                    continue;
                }
            }
        }

        self.queue.submit([encoder.finish()]);

        self.window.as_mut().unwrap().pre_present_notify();
        self.queue.present(frame);

        if needs_reconfigure {
            self.surface
                .as_mut()
                .unwrap()
                .configure(&self.device, &self.config.as_mut().unwrap());
        }
    }

    pub fn render_to_view(
        &mut self,
        camera: &Camera,
        world: &World,
        assets: &Assets,
        view: &TextureView,
        width: u32,
        height: u32,
    ) {
        self.sync_entities(world);
        self.sync_meshes(assets);
        self.sync_materials(assets);
        self.sync_textures(assets);
        self.sync_environment(world);

        let mut encoder = self
            .device
            .create_command_encoder(&CommandEncoderDescriptor::default());

        {
            let mut render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(CLEAR_COLOR),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.0),
                        store: StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });

            let view_matrix = camera.view_matrix();
            let projection_matrix = camera.projection_matrix(width as f32 / height as f32);

            let projection_view = projection_matrix * view_matrix;

            render_pass.set_pipeline(&self.pipeline);

            render_pass.set_bind_group(3, Some(&self.gpu_environment.bind_group), &[]);

            for (entity_id, entity) in &world.entities {
                if let Some(renderable) = entity.renderable.as_ref() {
                    if !renderable.visible {
                        continue;
                    }

                    let gpu_entity = self
                        .gpu_entities
                        .get(&entity_id)
                        .expect("GpuEntity missing after synchronization");

                    let gpu_mesh = self
                        .gpu_meshes
                        .get(&renderable.mesh_id)
                        .expect("GpuMesh missing after synchronization");

                    if let Some(material_id) = renderable.material_id.as_ref() {
                        let gpu_material = self
                            .gpu_materials
                            .get(material_id)
                            .expect("GpuMaterial missing after synchronization");

                        render_pass.set_bind_group(1, Some(&gpu_material.bind_group), &[]);

                        if let Some(texture) =
                            &assets.material_storage.get(material_id).unwrap().texture_id
                        {
                            let gpu_texture = self
                                .gpu_textures
                                .get(texture)
                                .expect("GpuTexture missing after synchronization");

                            render_pass.set_bind_group(2, Some(&gpu_texture.bind_group), &[]);
                        } else {
                            render_pass.set_bind_group(
                                2,
                                Some(&self.fallback_texture.bind_group),
                                &[],
                            );
                        }
                    } else {
                        render_pass.set_bind_group(
                            1,
                            Some(&self.default_gpu_material.bind_group),
                            &[],
                        );
                        render_pass.set_bind_group(2, Some(&self.fallback_texture.bind_group), &[]);
                    }

                    self.queue.write_buffer(
                        &gpu_entity.uniform_buffer,
                        0,
                        bytemuck::bytes_of(&TransformUniform::new(
                            world.model_matrix(*entity_id).to_cols_array(),
                            projection_view.to_cols_array(),
                        )),
                    );

                    render_pass.set_vertex_buffer(0, gpu_mesh.vertex_buffer.slice(..));
                    render_pass
                        .set_index_buffer(gpu_mesh.index_buffer.slice(..), IndexFormat::Uint32);

                    render_pass.set_bind_group(0, Some(&gpu_entity.uniform_bind_group), &[]);
                    render_pass.draw_indexed(0..gpu_mesh.index_count, 0, 0..1);
                } else {
                    continue;
                }
            }
        }

        self.queue.submit([encoder.finish()]);
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        if size.width == 0 || size.height == 0 {
            return;
        }

        if let Some(config) = self.config.as_mut() {
            config.width = size.width;
            config.height = size.height;
        }

        self.update_depth_resources();

        self.surface
            .as_mut()
            .unwrap()
            .configure(&self.device, &self.config.as_mut().unwrap());
    }

    fn reconfigure_surface(&self) {
        self.surface
            .as_ref()
            .unwrap()
            .configure(&self.device, &self.config.as_ref().unwrap());
        self.window.as_ref().unwrap().request_redraw();
    }

    fn create_depth_resources(
        device: &Device,
        width: u32,
        height: u32,
    ) -> (wgpu::Texture, TextureView) {
        let depth_texture = device.create_texture(&TextureDescriptor {
            label: Some("Depth Texture"),
            size: Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Depth32Float,
            usage: TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[TextureFormat::Depth32Float],
        });

        let depth_view = depth_texture.create_view(&TextureViewDescriptor::default());

        (depth_texture, depth_view)
    }

    fn update_depth_resources(&mut self) {
        if let Some(config) = self.config.as_mut() {
            let (depth_texture, depth_view) = Renderer::create_depth_resources(
                &self.device,
                config.width.max(1),
                config.height.max(1),
            );
            self.depth_texture = depth_texture;

            self.depth_view = depth_view;
        }
    }

    fn sync_meshes(&mut self, assets: &Assets) {
        self.gpu_meshes
            .retain(|id, _| assets.mesh_storage.contains_key(id));

        for (id, mesh) in &assets.mesh_storage {
            self.gpu_meshes
                .entry(*id)
                .or_insert_with(|| GpuMesh::new(mesh, &self.device));
        }
    }

    fn sync_entities(&mut self, world: &World) {
        self.gpu_entities.retain(|id, _| {
            world
                .entities
                .get(id)
                .is_some_and(|entity| entity.renderable.is_some())
        });

        for (entity_id, entity) in &world.entities {
            if entity.renderable.is_none() {
                continue;
            }

            self.gpu_entities
                .entry(*entity_id)
                .or_insert_with(|| GpuEntity::new(&self.device, &self.transform_bind_group_layout));
        }
    }

    fn sync_materials(&mut self, assets: &Assets) {
        self.gpu_materials
            .retain(|id, _| assets.material_storage.contains_key(id));

        for (id, material) in &assets.material_storage {
            let gpu_material = self.gpu_materials.entry(*id).or_insert_with(|| {
                GpuMaterial::new(&self.device, &self.material_bind_group_layout)
            });

            self.queue.write_buffer(
                &gpu_material.uniform_buffer,
                0,
                bytemuck::bytes_of(&MaterialUniform::new(
                    material.base_color,
                    material.uv_scale.to_array(),
                    material.uv_offset.to_array(),
                )),
            );
        }
    }

    fn sync_textures(&mut self, assets: &Assets) {
        self.gpu_textures
            .retain(|id, _| assets.texture_storage.contains_key(id));

        for (id, texture) in &assets.texture_storage {
            self.gpu_textures.entry(*id).or_insert_with(|| {
                GpuTexture::new(
                    texture,
                    &self.device,
                    &self.queue,
                    &self.texture_bind_group_layout,
                )
            });
        }
    }

    fn sync_environment(&mut self, world: &World) {
        self.queue.write_buffer(
            &self.gpu_environment.uniform_buffer,
            0,
            bytemuck::bytes_of(&EnvironmentUniform::new(
                world.environment.sun.direction.to_array(),
                world.environment.ambient_intensity,
                world.environment.sun.intensity,
            )),
        );
    }
}
