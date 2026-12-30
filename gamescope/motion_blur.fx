uniform int frameIndex < source = "framecount"; >;
uniform float frameMs < source = "frametime"; >;

static const float2 pixel = float2(BUFFER_RCP_WIDTH, BUFFER_RCP_HEIGHT);
#ifndef SHUTTER_PERCENT
#define SHUTTER_PERCENT 100
#endif
static const float shutter = SHUTTER_PERCENT / 100.0;

texture2D scene : COLOR;
sampler2D image { Texture = scene; AddressU = CLAMP; AddressV = CLAMP; };

#define PLANE(name, divisor, format) \
    texture2D name { Width = (BUFFER_WIDTH + divisor - 1) / divisor; Height = (BUFFER_HEIGHT + divisor - 1) / divisor; Format = format; };
PLANE(luma4, 4, R16F)
PLANE(luma16, 16, R16F)
PLANE(history4, 4, RGBA16F)
PLANE(history16, 16, RGBA16F)
PLANE(flow16, 16, RGBA16F)
PLANE(flow4, 4, RGBA16F)

sampler2D currentFine { Texture = luma4; AddressU = CLAMP; AddressV = CLAMP; };
sampler2D currentCoarse { Texture = luma16; AddressU = CLAMP; AddressV = CLAMP; };
sampler2D previousFine { Texture = history4; AddressU = CLAMP; AddressV = CLAMP; };
sampler2D previousCoarse { Texture = history16; AddressU = CLAMP; AddressV = CLAMP; };
sampler2D coarseFlow { Texture = flow16; AddressU = CLAMP; AddressV = CLAMP; MinFilter = POINT; MagFilter = POINT; };
sampler2D fineFlow { Texture = flow4; AddressU = CLAMP; AddressV = CLAMP; };

void Triangle(uint id : SV_VertexID, out float4 position : SV_Position, out float2 uv : TEXCOORD)
{
    uv = float2((id << 1) & 2, id & 2);
    position = float4(uv * float2(2.0, -2.0) + float2(-1.0, 1.0), 0.0, 1.0);
}

float3 Downsample(sampler2D source, float2 uv, float2 d)
{
    float2 other = float2(d.x, -d.y);
    return 0.25 * (tex2D(source, uv + d).rgb + tex2D(source, uv - d).rgb
                 + tex2D(source, uv + other).rgb + tex2D(source, uv - other).rgb);
}

float LumaFine(float4 position : SV_Position, float2 uv : TEXCOORD) : SV_Target
{
    return dot(Downsample(image, uv, pixel), float3(0.299, 0.587, 0.114));
}

float LumaCoarse(float4 position : SV_Position, float2 uv : TEXCOORD) : SV_Target
{
    return Downsample(currentFine, uv, 4.0 * pixel).r;
}

float2 Offset(int index)
{
    return float2(index % 3 - 1, index / 3 - 1);
}

float LoadPatch(sampler2D source, float2 uv, float2 spacing, out float patch[9])
{
    float low = 1.0, high = 0.0;
    [unroll] for (int i = 0; i < 9; ++i)
    {
        patch[i] = tex2Dlod(source, float4(uv + Offset(i) * spacing, 0.0, 0.0)).r;
        low = min(low, patch[i]);
        high = max(high, patch[i]);
    }
    return high - low;
}

float Cost(sampler2D history, float2 center, float2 spacing, float patch[9])
{
    float error = 0.0;
    [unroll] for (int i = 0; i < 9; ++i)
        error += abs(patch[i] - tex2Dlod(history, float4(center + Offset(i) * spacing, 0.0, 0.0)).r);
    return error;
}

bool HasHistory(float tag)
{
    return frameIndex > 0 && tag == float((frameIndex - 1) % 1024 + 1) && frameMs < 250.0;
}

float4 Estimate(float4 position : SV_Position, float2 uv : TEXCOORD) : SV_Target
{
    float4 last = tex2D(previousCoarse, uv);
    if (!HasHistory(last.a))
        return float4(0.0, 0.0, 60.0, 0.0);
    float fps = 1000.0 / lerp(1000.0 / max(last.g, 1.0), clamp(frameMs, 2.0, 100.0), 0.1);
    float2 spacing = pixel * 16.0;
    float patch[9];
    float2 motion = 0.0;
    if (LoadPatch(currentCoarse, uv, spacing, patch) >= 0.02)
    {
        float best = Cost(previousCoarse, uv, spacing, patch);
        if (best > 0.004)
        {
            for (int y = -4; y <= 4; ++y)
            for (int x = -4; x <= 4; ++x)
            {
                float2 offset = float2(x, y);
                float2 delta = offset * spacing;
                float error = Cost(previousCoarse, uv + delta, spacing, patch) + 0.004 * length(offset);
                if (error < best) { best = error; motion = delta; }
            }
        }
    }
    return float4(motion, fps, 1.0);
}

float4 Refine(float4 position : SV_Position, float2 uv : TEXCOORD) : SV_Target
{
    float4 coarse = tex2D(coarseFlow, uv);
    if (coarse.a < 0.5 || !HasHistory(tex2D(previousFine, uv).a))
        return 0.0;
    float2 spacing = pixel * 4.0;
    float patch[9];
    if (LoadPatch(currentFine, uv, spacing, patch) < 0.02)
        return 0.0;
    float best = Cost(previousFine, uv, spacing, patch);
    if (best < 0.0001)
        return 0.0;
    float2 motion = 0.0;
    for (int i = 1; i <= 12; ++i)
    {
        for (int axis = 0; axis < 4; ++axis)
        {
            float distancePx = float(i) * (axis < 2 ? -1.0 : 1.0);
            float2 delta = (axis % 2 == 0 ? float2(distancePx, 0.0) : float2(0.0, distancePx)) * spacing;
            float centerError = abs(patch[4] - tex2Dlod(previousFine, float4(uv + delta, 0.0, 0.0)).r);
            if (centerError >= best || (i > 4 && centerError > 0.02))
                continue;
            float error = Cost(previousFine, uv + delta, spacing, patch);
            if (error < best) { best = error; motion = delta; }
        }
        if (best < 0.0001)
            break;
    }
    if (best >= 0.0001)
    {
        for (int y = -2; y <= 2; ++y)
        for (int x = -2; x <= 2; ++x)
        {
            float2 delta = coarse.xy + float2(x, y) * spacing;
            float error = Cost(previousFine, uv + delta, spacing, patch);
            if (error < best) { best = error; motion = delta; }
        }
    }
    if (best > 1.35 || all(motion == 0.0))
        return 0.0;
    float2 center = uv + motion;
    float2 left = float2(Cost(previousFine, center - float2(spacing.x, 0.0), spacing, patch),
                         Cost(previousFine, center - float2(0.0, spacing.y), spacing, patch));
    float2 right = float2(Cost(previousFine, center + float2(spacing.x, 0.0), spacing, patch),
                          Cost(previousFine, center + float2(0.0, spacing.y), spacing, patch));
    float2 curvature = left + right - 2.0 * best;
    float2 subpixel = 0.5 * (left - right) / max(curvature, 0.00001);
    motion += clamp(subpixel, -0.5, 0.5) * step(0.00001, curvature) * spacing;
    float2 flow = motion * (coarse.z / 60.0);
    float4 history = tex2D(previousFine, uv + motion);
    float2 prior = history.gb;
    float speed = length(flow / pixel);
    float priorSpeed = length(prior / pixel);
    float alignment = dot(prior / pixel, flow / pixel) / max(speed * priorSpeed, 0.0001);
    float stability = HasHistory(history.a) ? smoothstep(0.5, 0.95, alignment) : 0.0;
    float limited = clamp(speed, priorSpeed * 0.65, priorSpeed * 1.35);
    float filtered = lerp(limited, priorSpeed, 0.55);
    flow *= lerp(1.0, filtered / max(speed, 0.0001), stability);
    return float4(flow, 0.0, 1.0);
}

float4 SaveFine(float4 position : SV_Position, float2 uv : TEXCOORD) : SV_Target
{
    return float4(tex2D(currentFine, uv).r, tex2D(fineFlow, uv).xy, float(frameIndex % 1024 + 1));
}

float4 SaveCoarse(float4 position : SV_Position, float2 uv : TEXCOORD) : SV_Target
{
    return float4(tex2D(currentCoarse, uv).r, tex2D(coarseFlow, uv).z, 0.0, float(frameIndex % 1024 + 1));
}

float4 Blur(float4 position : SV_Position, float2 uv : TEXCOORD) : SV_Target
{
    float4 original = tex2D(image, uv);
    float centerDistance = length((uv - float2(0.5, 0.5)) / pixel);
    float centerProtection = smoothstep(20.0, 40.0, centerDistance);
    if (centerProtection == 0.0)
        return original;
    float2 flow = tex2D(fineFlow, uv).xy;
    float2 velocity = flow * shutter;
    float pixels = length(velocity / pixel);
    if (pixels < 0.5)
        return original;
    velocity *= min(1.0, 128.0 / pixels);
    float2 direction = flow / pixel;
    float invSpeedSq = 1.0 / max(dot(direction, direction), 0.00001);
    float3 color = 0.0;
    float count = 0.0;
    [unroll] for (int i = 0; i < 16; ++i)
    {
        float t = (float(i) + 0.5) / 8.0 - 1.0;
        float2 sampleUV = uv + velocity * (0.5 * t);
        float2 neighbor = tex2Dlod(fineFlow, float4(sampleUV, 0.0, 0.0)).xy / pixel;
        float alignment = dot(direction, neighbor) * invSpeedSq;
        float weight = smoothstep(0.2, 0.8, alignment) * (1.0 - 0.85 * t * t);
        color += weight * tex2Dlod(image, float4(sampleUV, 0.0, 0.0)).rgb;
        count += weight;
    }
    float blend = centerProtection * smoothstep(0.5, 2.0, pixels) * smoothstep(0.0, 2.0, count);
    return float4(lerp(original.rgb, color / max(count, 0.00001), blend), original.a);
}

technique XylarBloxMotionBlur
{
    pass { VertexShader = Triangle; PixelShader = LumaFine; RenderTarget = luma4; }
    pass { VertexShader = Triangle; PixelShader = LumaCoarse; RenderTarget = luma16; }
    pass { VertexShader = Triangle; PixelShader = Estimate; RenderTarget = flow16; }
    pass { VertexShader = Triangle; PixelShader = Refine; RenderTarget = flow4; }
    pass { VertexShader = Triangle; PixelShader = SaveFine; RenderTarget = history4; }
    pass { VertexShader = Triangle; PixelShader = SaveCoarse; RenderTarget = history16; }
    pass { VertexShader = Triangle; PixelShader = Blur; }
}
