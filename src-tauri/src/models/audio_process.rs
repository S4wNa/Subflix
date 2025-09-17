use serde::{Deserialize,Serialize}
use std::path::PathBuf;
use std::fs;
use std::io;

#[derive(Debug, Clone,Serialize, Deserialize, PartialEq)]
pub enum MediaFormat {
    MP4,
    AVI,
    MOV,
    MKV,
    WEBM,
    WAV,
    MP3,
    FLAC,
    Unknown
}
impl MediaFormat {
   pub fn is_video(&self) -> bool {
        match self {
            Self::MP4 | Self::AVI | Self::MOV | Self::MKV | Self::WEBM => true,
            _=> false
        }
    }
   pub fn is_audio(&self )->bool {
        match self {
            Self::WAV | Self::MP3 | Self::FLAC => true,
            _=> false
        }
    }
   pub fn supports_subtitles(&self) -> bool {
        match self {
            Self::MP4 | Self::MKV =>true,
            _=>false
        }
     }

   pub fn is_supported (&self)->bool {
        match self  {

            Self::MP4 | Self::AVI | Self::MOV | Self::MKV | Self::WEBM |  Self::WAV | Self::MP3 | Self::FLAC =>true,
        _=> false
        }

     }


    pub fn from_extension(from_ext:&str)->Self {

        match from_ext.to_lowercase().as_str() {
            "mp4"=>Self::MP4,
            "avi" => Self::AVI,
            "mov" => Self::MOV,
            "mkv"=> Self::MKV,
            "webm" => Self::WEBM,
            "wav" =>Self::WAV,
            "mp3"=> Self::MP3,
            "flac"=> Self::FLAC,
            _=>Self::Unknown
        }
     }

    pub fn extension(&self) -> &str {

        match self{
            Self::MP4 =>"mp4",
            Self::AVI=>  "avi",
            Self::MOV=> "mov",
            Self::MKV=> "mkv",
            Self::WEBM=> "webm",
            Self::WAV=> "wav",
            Self::MP3=>"mp3",
            Self::FLAC=>"flac",
            Self::Unknown=>""
        }
     }
    }

#[derive(Debug,Clone)]
pub struct AudioData {
   pub samples:Vec<f32>,
   pub sample_rate:u32,
   pub channels:u16
}

impl AudioData {
   pub fn new(samples:Vec<f32>,sample_rate:u32,channels:u16)->Self {
        AudioData {
            samples,
            sample_rate,
            channels,
        }
    }
   pub fn sample_count(&self )->usize {
        self.samples.len()
    }


   pub fn duration(&self)->f64 {
       let samples:f64 = self.sample_count() as f64;
       let sample_rate:f64=  self.sample_rate as f64;
        let channels:f64 = self.channels as f64;
        let duration:f64 = (samples/sample_rate/channels);
        duration
    }

   pub fn is_mono(&self) ->bool{
        self.channels == 1 
    }

   pub fn is_stereo(&self) ->bool{
      self.channels == 2 
    }

   pub fn is_whisper_ready(&self) ->bool{
        self.sample_rate == 16000 && self.is_mono() 
    }

   pub fn to_mono(&self)->Result<Self,String> {
        
       if !self.is_valid() {
        return Err("Audio data invalid, to_mono failed".to_string());
       } 
    
    if (self.is_mono()) {
       Ok( self.clone())
    } 

    else if ( self.is_stereo()) {

        let mut vector_mono = Vec::<f32>::new();
        
        for pair in self.samples.chunks_exact(2) {
            let left = pair[0];
            let right = pair[1];
            let avg = (left+right)/2.0;
            vector_mono.push(avg)
        }

        Ok(AudioData {
            samples : vector_mono,
            sample_rate : self.sample_rate,
            channels : 1,  
        })
    } else {
        Ok(self.clone())
    }
} 
   pub fn resample(&self,new_sample_rate:u32)->Self { 

        if( new_sample_rate == self.sample_rate)  {
            self.clone()
        } else {
            self.clone()
        }
    }
   pub fn prepare_for_whisper(&self)->Result<Self,String> {
        let mono_audio = self.to_mono()?;
       Ok(mono_audio.resample(16000))
      
    }
   pub fn is_valid(&self)-> bool {
        !self.samples.is_empty() && 
        self.sample_rate > 0 && 
        (self.channels == 1 || self.channels == 2) 
    }
}

#[derive(Debug,Clone)]
pub struct MediaFile {
   pub path:PathBuf,
   pub format:MediaFormat,
   pub size_bytes:Option<u64>
}

impl MediaFile {
   pub fn new(path:PathBuf,format:MediaFormat,size_bytes:Option<u64>) -> Self {
        MediaFile {
            path,
            format,
            size_bytes
        }
    }

   pub fn from_path( path:&str) ->Result<MediaFile,String>{

        let path_buf : PathBuf = PathBuf::from(path);

       let extension = match path_buf.extension() {
            Some(ext)=> match ext.to_str() {
                Some(e)=>e,
                None=> return Err("Extension invalid".to_string()),
            },
            None=> return Err("Couldnt extract the extension from the path".to_string()),
        };
        let format = MediaFormat::from_extension(extension);
        

        let size_bytes = match fs::metadata(&path_buf) {
            Ok(meta)=>Some(meta.len()),
            Err(_)=>None
        };
        Ok(
            MediaFile {
                path: path_buf,
                format,
                size_bytes
            }
        )
    }
   pub fn exists(&self)->bool {

        self.path.exists()
    }
   pub fn is_valid(&self) ->bool{ 
        self.exists() && self.format.is_supported()
    }  

   pub fn is_audio(&self)->bool {

        self.format.is_audio()
    }
   pub fn is_video(&self)->bool {

        self.format.is_video()
    }
   pub fn  supports_subtitles(&self)->{
        self.format.supports_subtitles()
    }
}
 //     if (self.channels == 0 ) {
        //         return AudioData {
        //             samples:self.samples.clone(),
        //             sample_rate: new_sample_rate,
        //             channels:self.channels
        //         }
        //     }
        //     let old_frames = self.samples.len() / channels;
        //     if (old_frames == 0) {
        //         return AudioData {
        //             samples: Vec::new(),
        //             sample_rate:new_sample_rate,
        //             channels:self.channels
        //         }
        //     }
        //    let ratio = new_sample_rate as f64 / self.sample_rate as f64;
        //    let new_frame = ((old_frames as f64 * ratio).round()) as usize;
        //    if (new_frame == 0) {
        //     return AudioData {
        //         samples:Vec::new(),
        //         sample_rate:new_sample_rate,
        //         channels:self.channels
        //     }
        //    }
        //    let mut new_sample:  Vec<f32> = Vec::with_capacity(new_frame);
        //     for i in 0..new_frames {
        //     let old_pos = i as f64 * (old_frames as f64) / (new_frames as f64);
        //     let idx = old_pos.floor() as usize;         
        //     let frac = old_pos - (idx as f64);       
        //     for c in 0..channels {
        //         let curr_index = idx * channels + c;
        //         let curr = self.samples.get(curr_index).copied().unwrap_or(0.0) as f64;
        //         let next = if idx + 1 < old_frames {
        //             let next_index = (idx + 1) * channels + c;
        //             self.samples.get(next_index).copied().unwrap_or(curr as f32) as f64
        //         } else {
        //             curr
        //         };
        //         let value = curr * (1.0 - frac) + next * frac;
        //         new_samples.push(value as f32);
        //     }
        // }
        //         AudioData {
        //         samples: new_samples,
        //         sample_rate: new_sample_rate,
        //         channels: self.channels,
        // }